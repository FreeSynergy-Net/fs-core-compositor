//! A press on the head of a column sorts the table by that column (the first press ascending, the next on the same head the other way
//! round): the state is window-local (`MenuState::sort`), the rows follow the sort, a row keeps its record, the sorted head carries the order.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;

use std::collections::BTreeMap;
use std::fmt::Write;

use compose_support::Case;
use fs_core_compositor::compose::{SortChoice, compose};
use fs_core_compositor::description::ElementId;
use fs_core_engine::{Node, NodeId, SlotValue};
use table_support::{case, find, label, list_of, slot_of};

const PLACE: &str = "block:grid";

fn sorted_by(field: &str, descending: bool) -> Case {
    let mut case = case();
    case.menu.sort.insert(
        ElementId::parse(PLACE).unwrap(),
        SortChoice {
            field: field.to_owned(),
            descending,
        },
    );
    case
}

fn first_cells(case: &Case) -> Vec<String> {
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    list_of(table, "rows")
        .iter()
        .map(|row| label(&list_of(row, "cells")[0]))
        .collect()
}

fn column_cells(case: &Case, column: usize) -> Vec<String> {
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    list_of(table, "rows")
        .iter()
        .map(|row| label(&list_of(row, "cells")[column]))
        .collect()
}

fn heads(case: &Case) -> Vec<Node> {
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    list_of(table, "columns").to_vec()
}

#[test]
fn without_a_sort_the_rows_stand_in_the_order_of_the_page() {
    assert_eq!(
        first_cells(&case()),
        ["Buy bread", "Call Ben", "Water plants"]
    );
}

#[test]
fn a_sort_by_text_puts_the_rows_in_order_and_the_cells_follow() {
    assert_eq!(
        first_cells(&sorted_by("title", false)),
        ["Buy bread", "Call Ben", "Water plants"]
    );
    assert_eq!(
        first_cells(&sorted_by("title", true)),
        ["Water plants", "Call Ben", "Buy bread"]
    );
    assert_eq!(
        column_cells(&sorted_by("title", true), 2),
        ["0", "100", "40"]
    );
}

#[test]
fn numbers_sort_by_value_and_an_empty_cell_comes_last_either_way() {
    assert_eq!(
        column_cells(&sorted_by("progress", false), 2),
        ["0", "40", "100"]
    );
    assert_eq!(
        column_cells(&sorted_by("progress", true), 2),
        ["100", "40", "0"]
    );
    assert_eq!(
        column_cells(&sorted_by("due", false), 1),
        ["friday", "monday", ""],
        "the record without a due text is last"
    );
    assert_eq!(
        column_cells(&sorted_by("due", true), 1),
        ["monday", "friday", ""],
        "also last when descending"
    );
}

#[test]
fn a_sort_by_a_field_the_table_does_not_show_changes_nothing() {
    assert_eq!(
        first_cells(&sorted_by("nothing", false)),
        ["Buy bread", "Call Ben", "Water plants"]
    );
}

#[test]
fn the_selected_record_stays_selected_where_the_sort_moved_it() {
    let mut case = sorted_by("title", true);
    case.menu.selection = Some(
        fs_core_value::Reference::parse("urn:uuid:0190a000-0000-7000-8000-00000000a002").unwrap(),
    );
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let rows = list_of(table, "rows");
    let selected: Vec<bool> = rows
        .iter()
        .map(|row| row.state.has(fs_core_engine::StateFlag::Selected))
        .collect();
    assert_eq!(
        selected,
        [false, true, false],
        "Call Ben is second when descending"
    );
    assert_eq!(label(&list_of(&rows[1], "cells")[0]), "Call Ben");
}

#[test]
fn the_sorted_head_says_its_order_and_every_head_has_a_place_of_its_own() {
    let case = sorted_by("progress", true);
    let heads = heads(&case);
    let orders: Vec<Option<String>> = heads
        .iter()
        .map(|head| match slot_of(head, "order") {
            Some(SlotValue::Text(word)) => Some(word.as_str().to_owned()),
            _ => None,
        })
        .collect();
    assert_eq!(orders, [None, None, Some("descending".to_owned())]);
    let xs: Vec<i32> = heads.iter().map(|head| head.geometry.x()).collect();
    assert!(xs[0] < xs[1] && xs[1] < xs[2], "heads side by side: {xs:?}");
    assert!(
        heads
            .iter()
            .all(|head| head.geometry.width() > 0 && head.geometry.height() > 0)
    );
    let composed = compose(&case.input()).unwrap();
    assert_eq!(composed.head_count(), 3, "every column head can be pressed");
}

#[test]
fn a_press_on_a_head_sorts_ascending_then_the_other_way_round() {
    let case = case();
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let ids: Vec<NodeId> = list_of(table, "columns")
        .iter()
        .map(|head| head.id)
        .collect();
    let mut now: BTreeMap<ElementId, SortChoice> = BTreeMap::new();
    let place = ElementId::parse(PLACE).unwrap();
    let (at, first) = composed.sort_for_press(ids[2], &now).unwrap();
    assert_eq!(at, place);
    assert_eq!(
        first,
        SortChoice {
            field: "progress".to_owned(),
            descending: false
        }
    );
    now.insert(at.clone(), first);
    let (_, second) = composed.sort_for_press(ids[2], &now).unwrap();
    assert!(
        second.descending,
        "the second press on the same head reverses"
    );
    now.insert(at.clone(), second);
    let (_, third) = composed.sort_for_press(ids[2], &now).unwrap();
    assert!(!third.descending, "and the third turns it round again");
    let (_, other) = composed.sort_for_press(ids[0], &now).unwrap();
    assert_eq!(
        other,
        SortChoice {
            field: "title".to_owned(),
            descending: false
        }
    );
    let rows = list_of(table, "rows");
    assert!(
        composed.sort_for_press(rows[0].id, &now).is_none(),
        "a row is no head"
    );
}

#[test]
fn numbers_texts_and_empty_cells_have_one_total_order_and_a_sort_never_panics() {
    // "2" < "10" by number, "10" < "1a" by text, "1a" < "2" by text: a pairwise rule would be a cycle; the classes (numbers, texts, empty) are not
    let cells = ["1a", "10", "", "2", "b", "A", "7"];
    let mut records = String::new();
    for (at, cell) in cells.iter().enumerate() {
        write!(
            records,
            "\n[[record]]\nid = \"urn:uuid:0190a000-0000-7000-8000-0000000b{at:04}\"\ntitle = \"{cell}\"\n"
        )
        .unwrap();
    }
    let mut case = sorted_by("title", false);
    case.forms = compose_support::forms(&records);
    case.size = compose_support::size(400, 800);
    assert_eq!(
        first_cells(&case),
        ["2", "7", "10", "1a", "A", "b", ""],
        "numbers by value, then texts without case, then the empty cell"
    );
    let mut descending = sorted_by("title", true);
    descending.forms = compose_support::forms(&records);
    descending.size = compose_support::size(400, 800);
    assert_eq!(
        first_cells(&descending),
        ["b", "A", "1a", "10", "7", "2", ""],
        "the other way round; the empty cell stays last"
    );
}

/// The picture names the sorted head carries (the engine draws them from its icon set), one per head.
fn order_icons(case: &Case) -> Vec<Option<String>> {
    heads(case)
        .iter()
        .map(|head| match slot_of(head, "order-icon") {
            Some(SlotValue::Picture(name)) => Some(name.as_str().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_sorted_head_names_an_icon_for_its_direction_and_only_it_does() {
    assert_eq!(
        order_icons(&sorted_by("progress", false)),
        [None, None, Some("sort-ascending".to_owned())]
    );
    assert_eq!(
        order_icons(&sorted_by("progress", true)),
        [None, None, Some("sort-descending".to_owned())]
    );
    assert_eq!(
        order_icons(&case()),
        [None, None, None],
        "an unsorted table has no order mark"
    );
}

#[test]
fn the_icon_names_of_the_order_mark_are_a_setting() {
    use fs_core_engine::PictureName;
    let mut case = sorted_by("title", false);
    case.settings = case.settings.with_sort_icons(
        PictureName::parse("arrow-up").unwrap(),
        PictureName::parse("arrow-down").unwrap(),
    );
    assert_eq!(
        order_icons(&case),
        [Some("arrow-up".to_owned()), None, None]
    );
}
