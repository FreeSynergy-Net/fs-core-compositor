//! The menu of a column head through the window table and the fakes of the ports: a right click on a head opens the menu at the pointer, a
//! press on a check line hides the column, tells the host the layout and leaves the menu open (several columns in one go), best fit and reset
//! act on the whole table and close it, any other press only closes it.
//!
//! Pattern: Example-based rows over the window table (the pointer positions are the engine's raw input).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;
mod windows_support;

#[path = "windows_support/grid.rs"]
mod grid;

use fs_core_compositor::windows::InputOutcome;
use fs_core_compositor_contract::Engine;
use fs_core_engine::{Gesture, Node, Point};
use grid::{drawn, point, raw, setup};
use windows_support::{Fakes, person, request};

/// The lines of the head menu in the last scene: the label and the place of each menu entry that is a child of the root.
fn lines(fake: &Fakes) -> Vec<(String, Point)> {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    scene
        .root
        .children
        .iter()
        .filter(|node| node.block.as_str() == "menu-entry")
        .filter(|node| node.slots.iter().any(|slot| slot.name.as_str() == "label"))
        .map(|node: &Node| {
            (
                grid::text_of(node),
                Point {
                    x: node.geometry.x() + 5,
                    y: node.geometry.y() + 5,
                },
            )
        })
        .collect()
}

#[test]
fn a_right_click_on_a_head_opens_the_menu_and_hide_removes_the_column() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let on_head = point(heads[1].1 + 10, &fake);
    assert!(lines(&fake).is_empty(), "no menu yet");
    view.input(window, raw(Gesture::ContextRequest(on_head), on_head))
        .unwrap();
    let opened = lines(&fake);
    assert_eq!(opened[0].0, "title", "the first line hides the column");
    assert!(
        opened.len() >= 3,
        "the fields and the two sorts: {opened:?}"
    );
    let outcome = view
        .input(window, raw(Gesture::Press(opened[0].1), opened[0].1))
        .unwrap();
    assert!(
        matches!(outcome, InputOutcome::GridLayoutChanged { .. }),
        "{outcome:?}"
    );
    assert!(
        !lines(&fake).is_empty(),
        "a check line leaves the menu open"
    );
    assert_eq!(drawn(&fake).0.len(), heads.len() - 1, "one column less");
}

#[test]
fn a_press_elsewhere_only_closes_the_menu() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let on_head = point(heads[0].1 + 10, &fake);
    view.input(window, raw(Gesture::ContextRequest(on_head), on_head))
        .unwrap();
    assert!(!lines(&fake).is_empty(), "the menu is open");
    let away = Point { x: 2000, y: 2000 };
    let outcome = view.input(window, raw(Gesture::Press(away), away)).unwrap();
    assert_eq!(outcome, InputOutcome::Ignored);
    assert!(lines(&fake).is_empty(), "the menu closed");
    assert_eq!(drawn(&fake).0.len(), heads.len(), "no column changed");
}

/// The place of the line with these words in the open menu.
fn line_at(fake: &Fakes, label: &str) -> Point {
    let all = lines(fake);
    all.iter()
        .find(|(text, _)| text == label)
        .unwrap_or_else(|| panic!("no line {label:?} in the head menu: {all:?}"))
        .1
}

#[test]
fn several_checks_in_a_row_keep_the_menu_open_and_the_last_column_stays() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let on_head = point(heads[0].1 + 10, &fake);
    view.input(window, raw(Gesture::ContextRequest(on_head), on_head))
        .unwrap();
    for (index, head) in heads.iter().enumerate().skip(1) {
        let at = line_at(&fake, &head.0);
        let outcome = view.input(window, raw(Gesture::Press(at), at)).unwrap();
        assert!(
            matches!(outcome, InputOutcome::GridLayoutChanged { .. }),
            "{outcome:?}"
        );
        assert!(!lines(&fake).is_empty(), "the menu stays open");
        assert_eq!(drawn(&fake).0.len(), heads.len() - index, "one column less");
    }
    // the last drawn column is locked: its line does nothing and the menu stays
    let at = line_at(&fake, &heads[0].0);
    let outcome = view.input(window, raw(Gesture::Press(at), at)).unwrap();
    assert_eq!(
        outcome,
        InputOutcome::Ignored,
        "the last column cannot be unchecked"
    );
    assert_eq!(drawn(&fake).0.len(), 1, "one column is always drawn");
    // a checked-off column comes back with its line, the menu still open
    let again = line_at(&fake, &heads[1].0);
    view.input(window, raw(Gesture::Press(again), again))
        .unwrap();
    assert_eq!(drawn(&fake).0.len(), 2);
    assert!(!lines(&fake).is_empty(), "the menu is still open");
}

#[test]
fn best_fit_makes_every_drawn_column_as_wide_as_measured_and_closes_the_menu() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let on_head = point(heads[0].1 + 10, &fake);
    view.input(window, raw(Gesture::ContextRequest(on_head), on_head))
        .unwrap();
    fake.draw.answer_fit_width(Some(222));
    let at = line_at(&fake, "Best fit");
    let outcome = view.input(window, raw(Gesture::Press(at), at)).unwrap();
    assert!(
        matches!(outcome, InputOutcome::GridLayoutChanged { .. }),
        "{outcome:?}"
    );
    assert!(lines(&fake).is_empty(), "the menu closed");
    for (label, _, width) in drawn(&fake).0 {
        assert_eq!(width, 222, "{label} is as wide as measured");
    }
}

#[test]
fn reset_tells_the_host_the_empty_layout_and_closes_the_menu() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let on_head = point(heads[0].1 + 10, &fake);
    view.input(window, raw(Gesture::ContextRequest(on_head), on_head))
        .unwrap();
    let hide = line_at(&fake, &heads[1].0);
    view.input(window, raw(Gesture::Press(hide), hide)).unwrap();
    assert_eq!(drawn(&fake).0.len(), heads.len() - 1);
    let at = line_at(&fake, "Reset layout");
    let outcome = view.input(window, raw(Gesture::Press(at), at)).unwrap();
    match outcome {
        InputOutcome::GridLayoutChanged { text, .. } => {
            assert!(
                text.is_empty(),
                "the empty text: the host deletes the layout"
            );
        }
        other => panic!("{other:?}"),
    }
    assert!(lines(&fake).is_empty(), "the menu closed");
    assert_eq!(drawn(&fake).0.len(), heads.len(), "every column is back");
}

#[test]
fn the_sort_item_opens_its_two_directions_and_a_direction_sorts_and_closes_the_menu() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, rows_before) = drawn(&fake);
    let on_head = point(heads[0].1 + 10, &fake);
    view.input(window, raw(Gesture::ContextRequest(on_head), on_head))
        .unwrap();
    let words: Vec<String> = lines(&fake).into_iter().map(|(text, _)| text).collect();
    assert!(words.contains(&"Sort".to_owned()), "one item: {words:?}");
    assert!(
        !words.contains(&"Sort descending".to_owned()),
        "the directions are not shown yet"
    );
    let at = line_at(&fake, "Sort");
    let outcome = view.input(window, raw(Gesture::Press(at), at)).unwrap();
    assert_eq!(outcome, InputOutcome::Ignored, "no layout, no sort yet");
    let words: Vec<String> = lines(&fake).into_iter().map(|(text, _)| text).collect();
    assert!(
        words.contains(&"Sort descending".to_owned()),
        "the menu stays open and shows the directions: {words:?}"
    );
    let at = line_at(&fake, "Sort descending");
    view.input(window, raw(Gesture::Press(at), at)).unwrap();
    assert!(lines(&fake).is_empty(), "a direction closes the menu");
    let (_, rows_after) = drawn(&fake);
    assert_eq!(rows_after.len(), rows_before.len());
    assert_ne!(
        rows_after, rows_before,
        "the table is sorted the other way round"
    );
}
