//! Rows of the scroll of a list that does not fit: the window keeps the first shown item of each such list, the wheel moves it (never
//! past the last page, never before the first item), the list node says how many items there are and where it starts, and a press on an
//! item after a scroll selects the record that item shows.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod windows_support;

use std::fmt::Write;

use compose_support::{TASKS, task_form};
use fs_core_compositor::windows::{CompositorLimits, InputOutcome};
use fs_core_compositor_contract::Engine;
use fs_core_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine::{BlockName, Gesture, Node, Point, RawInput, SlotName, SlotValue, StateFlag};
use windows_support::{Fakes, fakes_described, frontend, person, read_text, request};

fn records(count: usize) -> String {
    let mut text = String::from("secret = [\"token\"]\n");
    for n in 0..count {
        writeln!(
            text,
            "\n[[record]]\nid = \"urn:uuid:0190a000-0000-7000-8000-0000000b{n:04}\"\ntitle = \"Task {n}\"\ntoken = \"s{n}\""
        )
        .unwrap();
    }
    text
}

/// A description without the action, so a press on an item only selects it.
fn without_action() -> String {
    let a = TASKS.find("[[action]]").unwrap();
    let b = TASKS.find("[[message]]").unwrap();
    let mut text = TASKS.to_owned();
    text.replace_range(a..b, "");
    text
}

fn setup(count: usize) -> Fakes {
    setup_with(&without_action(), count)
}

fn setup_with(text: &str, count: usize) -> Fakes {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(text))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![records(count).into_bytes()],
        }],
    );
    fake
}

fn wheel(x: i32, y: i32, vertical: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Scroll {
            horizontal: 0,
            vertical,
        },
    }
}

fn walk(node: &Node, out: &mut Vec<Node>) {
    out.push(node.clone());
    node.children.iter().for_each(|child| walk(child, out));
}

fn nodes(fake: &Fakes, block: &str) -> Vec<Node> {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse(block).unwrap();
    all.into_iter().filter(|n| n.block == wanted).collect()
}

fn text_of(node: &Node, slot: &str) -> Option<String> {
    let wanted = SlotName::parse(slot).unwrap();
    node.slots
        .iter()
        .find(|s| s.name == wanted)
        .and_then(|s| match &s.value {
            SlotValue::Text(t) => Some(t.as_str().to_owned()),
            _ => None,
        })
}

fn number_of(node: &Node, slot: &str) -> Option<i64> {
    let wanted = SlotName::parse(slot).unwrap();
    node.slots
        .iter()
        .find(|s| s.name == wanted)
        .and_then(|s| match &s.value {
            SlotValue::Number(n) => Some(*n),
            _ => None,
        })
}

fn shown(fake: &Fakes) -> Vec<String> {
    nodes(fake, "item")
        .iter()
        .map(|n| text_of(n, "label").unwrap())
        .collect()
}

fn center(node: &Node) -> (i32, i32) {
    let g = &node.geometry;
    (
        g.x() + i32::try_from(g.width() / 2).unwrap(),
        g.y() + i32::try_from(g.height() / 2).unwrap(),
    )
}

#[test]
fn a_list_that_does_not_fit_scrolls_with_the_wheel_and_stops_at_both_ends() {
    let fake = setup(200);
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let first_page = shown(&fake);
    let fit = first_page.len();
    assert!(fit > 3 && fit < 200, "a page of {fit} items");
    assert_eq!(first_page[0], "Task 0");
    let list = &nodes(&fake, "list")[0];
    assert_eq!(
        (number_of(list, "count"), number_of(list, "offset")),
        (Some(200), Some(0))
    );
    let (x, y) = center(&nodes(&fake, "item")[0]);
    assert_eq!(
        view.input(window, wheel(x, y, 2)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(shown(&fake)[0], "Task 2");
    assert_eq!(number_of(&nodes(&fake, "list")[0], "offset"), Some(2));
    view.input(window, wheel(x, y, 100_000)).unwrap();
    assert_eq!(
        shown(&fake)[0],
        format!("Task {}", 200 - fit),
        "never past the last page"
    );
    assert_eq!(shown(&fake).len(), fit);
    view.input(window, wheel(x, y, -1)).unwrap();
    assert_eq!(shown(&fake)[0], format!("Task {}", 200 - fit - 1));
    view.input(window, wheel(x, y, -100_000)).unwrap();
    assert_eq!(shown(&fake)[0], "Task 0", "never before the first item");
}

#[test]
fn a_press_after_a_scroll_selects_the_record_the_item_shows() {
    let fake = setup(200);
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (x, y) = center(&nodes(&fake, "item")[0]);
    view.input(window, wheel(x, y, 3)).unwrap();
    let (x, y) = center(&nodes(&fake, "item")[1]);
    view.input(window, press(x, y)).unwrap();
    let selected: Vec<String> = nodes(&fake, "item")
        .iter()
        .filter(|n| n.state.has(StateFlag::Selected))
        .map(|n| text_of(n, "label").unwrap())
        .collect();
    assert_eq!(
        selected,
        ["Task 4"],
        "the second item shown after a scroll of 3"
    );
    // a selection whose record scrolls out of view is dropped: it is not back when the list scrolls back
    view.input(window, wheel(x, y, 100_000)).unwrap();
    assert!(
        nodes(&fake, "item")
            .iter()
            .all(|n| !n.state.has(StateFlag::Selected)),
        "the selected record is on another page"
    );
    view.input(window, wheel(x, y, -100_000)).unwrap();
    assert!(
        nodes(&fake, "item")
            .iter()
            .all(|n| !n.state.has(StateFlag::Selected)),
        "the selection went when its record was no longer drawn"
    );
}

#[test]
fn a_selection_scrolled_out_of_view_hands_off_nothing_from_a_line_that_needs_one() {
    let mut text = without_action();
    text.push_str(
        "\n[[menu]]\nelem = \"menu:1\"\nkind = \"menu\"\nlabel = \"tasks-heading\"\n\n[[menu.entries]]\nelem = \"menu:1.0\"\nkind = \"command\"\nlabel = \"tasks-heading\"\nsource = 1\ncommand = \"tasks.delete\"\non = \"selected\"\n",
    );
    let fake = setup_with(&text, 200);
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (x, y) = center(&nodes(&fake, "item")[0]);
    view.input(window, press(x, y)).unwrap();
    view.input(window, wheel(x, y, 100_000)).unwrap();
    // open the menu: the line Delete needs a selection and there is none any more
    let (mx, my) = center(&nodes(&fake, "menu-entry")[0]);
    view.input(window, press(mx, my)).unwrap();
    let delete = nodes(&fake, "menu-entry")[1].clone();
    assert!(delete.state.has(StateFlag::Disabled));
    let (dx, dy) = center(&delete);
    assert_eq!(
        view.input(window, press(dx, dy)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(fake.sink.handed().len(), 0, "nothing was handed off");
}

#[test]
fn a_list_that_fits_has_no_scroll_and_no_count() {
    let fake = setup(3);
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let list = &nodes(&fake, "list")[0];
    assert_eq!(
        (number_of(list, "count"), number_of(list, "offset")),
        (None, None)
    );
    let (x, y) = center(&nodes(&fake, "item")[0]);
    assert_eq!(
        view.input(window, wheel(x, y, 5)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(shown(&fake), ["Task 0", "Task 1", "Task 2"]);
}

fn press(x: i32, y: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Press(Point { x, y }),
    }
}

#[test]
fn the_page_keys_move_a_list_by_one_page_less_one_item_and_home_and_end_go_to_the_ends() {
    let fake = setup(200);
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let fit = shown(&fake).len();
    let key = windows_support::menu::key;
    assert_eq!(
        view.input(window, key("page-down")).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        shown(&fake)[0],
        format!("Task {}", fit - 1),
        "a page less the item that stays in view"
    );
    view.input(window, key("page-up")).unwrap();
    assert_eq!(shown(&fake)[0], "Task 0");
    view.input(window, key("end")).unwrap();
    assert_eq!(shown(&fake)[0], format!("Task {}", 200 - fit));
    view.input(window, key("home")).unwrap();
    assert_eq!(shown(&fake)[0], "Task 0");
}
