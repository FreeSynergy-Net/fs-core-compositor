//! Rows of the selection model: a press on an item selects its record (the item carries the state `Selected`), the menu lines that need
//! a selection are enabled and act on the selected record, and a press on another item moves the selection.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports (the records come through the sources port).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod windows_support;

use compose_support::{RECORDS, TASK_ID_2, TASKS, task_form};
use fs_core_compositor::windows::{CompositorLimits, InputOutcome};
use fs_core_compositor_contract::Engine;
use fs_core_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine::{BlockName, Gesture, Node, Point, RawInput, StateFlag};
use fs_core_value::Reference;
use windows_support::{Fakes, fakes_described, frontend, person, read_text, request};

/// The tasks description with a menu: the line Delete needs a selection.
fn with_menu(drop_action: bool) -> String {
    let mut text = TASKS.to_owned();
    if drop_action {
        let a = text.find("[[action]]").unwrap();
        let b = text.find("[[message]]").unwrap();
        text.replace_range(a..b, "");
    }
    text.push_str(
        r#"
[[menu]]
elem = "menu:1"
kind = "menu"
label = "tasks-heading"

[[menu.entries]]
elem = "menu:1.0"
kind = "command"
label = "tasks-heading"
source = 1
command = "tasks.delete"
on = "selected"
"#,
    );
    text
}

fn setup(drop_action: bool) -> Fakes {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&with_menu(drop_action)))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![RECORDS.as_bytes().to_vec()],
        }],
    );
    fake
}

fn press(x: i32, y: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Press(Point { x, y }),
    }
}

fn nodes_of(fake: &Fakes, block: &str) -> Vec<Node> {
    fn walk(node: &Node, out: &mut Vec<Node>) {
        out.push(node.clone());
        node.children.iter().for_each(|child| walk(child, out));
    }
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse(block).unwrap();
    all.into_iter().filter(|n| n.block == wanted).collect()
}

fn center(node: &Node) -> (i32, i32) {
    let g = &node.geometry;
    (
        g.x() + i32::try_from(g.width() / 2).unwrap(),
        g.y() + i32::try_from(g.height() / 2).unwrap(),
    )
}

fn selected_items(fake: &Fakes) -> Vec<bool> {
    nodes_of(fake, "item")
        .iter()
        .map(|n| n.state.has(StateFlag::Selected))
        .collect()
}

/// The second menu entry: the line Delete below the open line (the bar holds the first).
fn delete_entry(fake: &Fakes) -> Node {
    nodes_of(fake, "menu-entry")
        .into_iter()
        .nth(1)
        .expect("the entry Delete is composed while the menu is open")
}

fn id(text: &str) -> Reference {
    Reference::parse(text).unwrap()
}

#[test]
fn a_press_on_an_item_selects_it_and_enables_the_lines_that_need_a_selection() {
    let fake = setup(false);
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert_eq!(selected_items(&fake), [false, false]);
    // open the menu: Delete is disabled without a selection
    let (x, y) = center(&nodes_of(&fake, "menu-entry")[0]);
    view.input(window, press(x, y)).unwrap();
    assert!(delete_entry(&fake).state.has(StateFlag::Disabled));
    // close it by a press on the first line again, then press the second item
    view.input(window, press(x, y)).unwrap();
    let (ix, iy) = center(&nodes_of(&fake, "item")[1]);
    match view.input(window, press(ix, iy)).unwrap() {
        InputOutcome::HandedOff(request) => {
            assert_eq!(request.word().as_str(), "tasks.open");
            assert_eq!(request.record, Some(id(TASK_ID_2)));
        }
        other => panic!("a hand-off was expected, got {other:?}"),
    }
    assert_eq!(
        selected_items(&fake),
        [false, true],
        "the pressed item is selected"
    );
    // the line is enabled now and acts on the SELECTED record
    view.input(window, press(x, y)).unwrap();
    assert!(!delete_entry(&fake).state.has(StateFlag::Disabled));
    let (dx, dy) = center(&delete_entry(&fake));
    match view.input(window, press(dx, dy)).unwrap() {
        InputOutcome::HandedOff(request) => {
            assert_eq!(request.word().as_str(), "tasks.delete");
            assert_eq!(request.record, Some(id(TASK_ID_2)));
        }
        other => panic!("a hand-off was expected, got {other:?}"),
    }
}

#[test]
fn a_press_on_another_item_moves_the_selection() {
    let fake = setup(true);
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (x, y) = center(&nodes_of(&fake, "item")[0]);
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored,
        "an item without an action is only selected"
    );
    assert_eq!(selected_items(&fake), [true, false]);
    let (x, y) = center(&nodes_of(&fake, "item")[1]);
    view.input(window, press(x, y)).unwrap();
    assert_eq!(selected_items(&fake), [false, true]);
}

/// The same list with only the first task: the second record is gone from the source.
const ONLY_FIRST: &str = r#"
[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a001"
title = "Buy bread"
"#;

#[test]
fn a_selection_whose_record_is_no_longer_drawn_goes_and_its_line_hands_off_nothing() {
    let fake = setup(true);
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (ix, iy) = center(&nodes_of(&fake, "item")[1]);
    view.input(window, press(ix, iy)).unwrap();
    assert_eq!(
        selected_items(&fake),
        [false, true],
        "the second task is selected"
    );
    // the state is replaced: the source no longer has the second task
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![ONLY_FIRST.as_bytes().to_vec()],
        }],
    );
    view.redraw_all().unwrap();
    assert_eq!(
        selected_items(&fake),
        [false],
        "the selection of a record that is not drawn is cleared"
    );
    let (x, y) = center(&nodes_of(&fake, "menu-entry")[0]);
    view.input(window, press(x, y)).unwrap();
    assert!(
        delete_entry(&fake).state.has(StateFlag::Disabled),
        "the line that needs a selection is disabled again"
    );
    let (dx, dy) = center(&delete_entry(&fake));
    assert_eq!(
        view.input(window, press(dx, dy)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(fake.sink.handed().len(), 0, "nothing was handed off");
}

/// The tasks list with a text field bound to the title of the record.
fn with_field() -> String {
    let mut text = with_menu(true);
    text.push_str(
        r#"
[[page.place]]
elem = "block:main/field"
at = "field"
block = "form-field"
source = 1

[[page.place.bind]]
elem = "bind:field/1"
slot = "value"
nth = 0
field = "title"
role = "input"
"#,
    );
    text
}

fn field_value(fake: &Fakes) -> Option<String> {
    nodes_of(fake, "form-field").first().and_then(|node| {
        node.slots.iter().find_map(|slot| match &slot.value {
            fs_core_engine::SlotValue::Text(text) if slot.name.as_str() == "value" => {
                Some(text.as_str().to_owned())
            }
            _ => None,
        })
    })
}

#[test]
fn a_text_field_shows_the_selected_record_and_forgets_what_was_typed_when_the_selection_moves() {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&with_field()))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![RECORDS.as_bytes().to_vec()],
        }],
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert_eq!(field_value(&fake).as_deref(), Some("Buy bread"));
    let (ix, iy) = center(&nodes_of(&fake, "item")[1]);
    view.input(window, press(ix, iy)).unwrap();
    assert_eq!(
        field_value(&fake).as_deref(),
        Some("Call Ben"),
        "the field follows the selected record"
    );
    let (fx, fy) = center(&nodes_of(&fake, "form-field")[0]);
    view.input(window, press(fx, fy)).unwrap();
    view.input(
        window,
        RawInput {
            position: None,
            gesture: Gesture::TextInput(fs_core_engine::DisplayText::new("!").unwrap()),
        },
    )
    .unwrap();
    assert_eq!(field_value(&fake).as_deref(), Some("Call Ben!"));
    let (ix, iy) = center(&nodes_of(&fake, "item")[0]);
    view.input(window, press(ix, iy)).unwrap();
    assert_eq!(
        field_value(&fake).as_deref(),
        Some("Buy bread"),
        "typed text is gone with the selection that it belonged to"
    );
}

#[test]
fn typing_into_a_secret_field_never_draws_the_text() {
    let described = with_field().replace("field = \"title\"", "field = \"token\"");
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&described))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![RECORDS.as_bytes().to_vec()],
        }],
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (fx, fy) = center(&nodes_of(&fake, "form-field")[0]);
    view.input(window, press(fx, fy)).unwrap();
    view.input(
        window,
        RawInput {
            position: None,
            gesture: Gesture::TextInput(fs_core_engine::DisplayText::new("hunter2").unwrap()),
        },
    )
    .unwrap();
    assert_eq!(
        field_value(&fake),
        None,
        "a secret field has no text value in the scene"
    );
    let field = &nodes_of(&fake, "form-field")[0];
    assert!(
        field
            .slots
            .iter()
            .any(|slot| slot.name.as_str() == "value"
                && slot.value == fs_core_engine::SlotValue::Masked),
        "the field stays masked"
    );
}

#[test]
fn bidi_and_zero_width_characters_are_not_typed() {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&with_field()))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![RECORDS.as_bytes().to_vec()],
        }],
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (fx, fy) = center(&nodes_of(&fake, "form-field")[0]);
    view.input(window, press(fx, fy)).unwrap();
    view.input(
        window,
        RawInput {
            position: None,
            gesture: Gesture::TextInput(
                fs_core_engine::DisplayText::new("a\u{202e}b\u{200b}c").unwrap(),
            ),
        },
    )
    .unwrap();
    assert_eq!(field_value(&fake).as_deref(), Some("Buy breadabc"));
}
