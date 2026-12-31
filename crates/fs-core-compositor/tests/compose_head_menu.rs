//! The head menu in the composed scene: its lines stay inside the window, the last shown column cannot be hidden, and an added column is
//! worded with the label of its column.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;

use fs_core_compositor::compose::{HeadMenu, compose};
use fs_core_compositor::description::ElementId;
use fs_core_engine::Point;
use table_support::{BLOCKS, label, named_case};

/// The case with the engine also listing the menu blocks, so that the lines are drawn as menu entries.
fn menu_case() -> compose_support::Case {
    let mut case = named_case();
    let mut names: Vec<&str> = BLOCKS.to_vec();
    names.extend(["menu-bar", "menu-entry"]);
    case.supported = compose_support::menu_blocks(&names);
    case
}

fn menu_at(x: i32, y: i32) -> HeadMenu {
    HeadMenu {
        place: ElementId::parse("block:grid").unwrap(),
        field: "title".to_owned(),
        at: Point { x, y },
        row: None,
        sub_open: false,
    }
}

fn entries(composed: &fs_core_compositor::compose::Composed) -> Vec<&fs_core_engine::Node> {
    composed
        .scene()
        .root
        .children
        .iter()
        .filter(|node| node.block.as_str() == "menu-entry")
        .collect()
}

#[test]
fn the_lines_stay_inside_the_window_near_the_edges() {
    let mut case = menu_case();
    case.menu.head_menu = Some(menu_at(10_000, 10_000));
    let composed = compose(&case.input()).unwrap();
    let lines = entries(&composed);
    assert!(lines.len() >= 3, "{} lines", lines.len());
    for line in lines {
        let (x, y) = (i64::from(line.geometry.x()), i64::from(line.geometry.y()));
        assert!(
            x >= 0 && x + i64::from(line.geometry.width()) <= 400,
            "x {x}"
        );
        assert!(
            y >= 0 && y + i64::from(line.geometry.height()) <= 400,
            "y {y}"
        );
    }
}

#[test]
fn the_menu_is_a_check_per_field_a_divider_one_sort_item_and_the_last_column_stays() {
    let mut case = menu_case();
    case.menu.head_menu = Some(menu_at(20, 60));
    let composed = compose(&case.input()).unwrap();
    let lines = entries(&composed);
    // three fields, a divider, ONE sort item, a divider, best fit, reset
    assert_eq!(lines.len(), 8, "{} lines", lines.len());
    assert_eq!(
        label(lines[0]),
        "title",
        "the first line is the check of the first field"
    );
    assert!(
        lines[0].state.has(fs_core_engine::StateFlag::Selected),
        "a drawn column is checked"
    );
    assert!(
        !lines[0].state.has(fs_core_engine::StateFlag::Disabled),
        "three columns: hiding is offered"
    );
    // a layout that shows only `title`: the last shown column cannot be hidden, the others can be added
    case.settings = fs_core_compositor::compose::ComposeSettings::standard().with_grid_layout(
        &fs_object_grid_layout::GridKey::parse("net.freesynergy.Tasks/table-record/tasks").unwrap(),
        "title\ndue hidden\nprogress hidden\n",
    );
    let composed = compose(&case.input()).unwrap();
    let lines = entries(&composed);
    assert!(
        lines[0].state.has(fs_core_engine::StateFlag::Disabled),
        "the last drawn column stays"
    );
    assert!(
        !lines[1].state.has(fs_core_engine::StateFlag::Selected),
        "a hidden column is not checked"
    );
    assert!(
        !lines[1].state.has(fs_core_engine::StateFlag::Disabled),
        "and it can be added"
    );
}

/// Whether a menu entry carries the flag slot `name`.
fn flagged(node: &fs_core_engine::Node, name: &str) -> bool {
    node.slots.iter().any(|slot| {
        slot.name.as_str() == name && slot.value == fs_core_engine::SlotValue::Flag(true)
    })
}

#[test]
fn only_the_check_entries_carry_the_flag_stays_open_and_none_is_locked_while_columns_are_drawn() {
    let mut case = menu_case();
    case.menu.head_menu = Some(menu_at(10, 10));
    let composed = compose(&case.input()).unwrap();
    let lines: Vec<_> = entries(&composed)
        .into_iter()
        .filter(|node| node.slots.iter().any(|slot| slot.name.as_str() == "label"))
        .collect();
    let open = lines
        .iter()
        .filter(|node| flagged(node, "stays-open"))
        .count();
    assert!(open >= 2, "the checks stay open: {open}");
    assert!(
        open < lines.len(),
        "the sorts, best fit and reset close the menu: {open} of {}",
        lines.len()
    );
    assert!(
        lines.iter().all(|node| !flagged(node, "locked")),
        "more than one column is drawn, so no check is locked"
    );
}

/// The words of the lines of the cell menu of the first row, with at most `most` rows composed.
fn copy_words(most: usize) -> Vec<String> {
    let mut case = menu_case();
    case.settings = case.settings.with_max_items(most);
    let mut menu = menu_at(10, 10);
    menu.row = Some("0".to_owned());
    case.menu.head_menu = Some(menu);
    let composed = compose(&case.input()).unwrap();
    entries(&composed)
        .into_iter()
        .filter_map(|node| {
            node.slots.iter().find_map(|slot| match &slot.value {
                fs_core_engine::SlotValue::Text(text) if slot.name.as_str() == "label" => {
                    Some(text.as_str().to_owned())
                }
                _ => None,
            })
        })
        .collect()
}

#[test]
fn the_copy_menu_of_a_cut_table_says_that_only_the_shown_lines_are_copied() {
    let whole = copy_words(100);
    assert_eq!(whole, ["Copy cell", "Copy row", "Copy column"]);
    let cut = copy_words(2);
    assert_eq!(
        cut,
        ["Copy cell", "Copy row", "Copy column (shown lines only)"],
        "three records, two composed"
    );
}

/// The labels and left edges of the lines of the open menu that have words.
fn words_and_places(composed: &fs_core_compositor::compose::Composed) -> Vec<(String, i32)> {
    entries(composed)
        .into_iter()
        .filter(|node| node.slots.iter().any(|slot| slot.name.as_str() == "label"))
        .map(|node| (label(node), node.geometry.x()))
        .collect()
}

#[test]
fn the_sort_is_one_item_and_its_two_directions_stand_beside_it_only_while_it_is_open() {
    let mut case = menu_case();
    case.menu.head_menu = Some(menu_at(20, 60));
    let closed = compose(&case.input()).unwrap();
    let closed_words = words_and_places(&closed);
    assert!(
        closed_words.iter().any(|(word, _)| word == "Sort"),
        "one item: {closed_words:?}"
    );
    assert!(
        closed_words
            .iter()
            .all(|(word, _)| !word.contains("ascending")),
        "the directions are not in the first panel"
    );
    let sort = entries(&closed)
        .into_iter()
        .find(|node| node.slots.iter().any(|s| s.name.as_str() == "submenu"))
        .expect("the sort item is marked as a submenu");
    assert!(!flagged(sort, "open"), "closed");
    assert!(flagged(sort, "stays-open"), "pressing it keeps the menu");
    let mut open = menu_at(20, 60);
    open.sub_open = true;
    case.menu.head_menu = Some(open);
    let shown = compose(&case.input()).unwrap();
    let words = words_and_places(&shown);
    let panel_x = words[0].1;
    let ascending = words
        .iter()
        .find(|(word, _)| word == "Sort ascending")
        .expect("ascending is shown");
    assert!(words.iter().any(|(word, _)| word == "Sort descending"));
    assert!(
        ascending.1 != panel_x,
        "the directions stand in a column of their own: {words:?}"
    );
}

#[test]
fn a_divider_line_of_the_head_menu_carries_nothing_but_its_flag() {
    let mut case = menu_case();
    case.menu.head_menu = Some(menu_at(10, 10));
    let composed = compose(&case.input()).unwrap();
    let dividers: Vec<_> = entries(&composed)
        .into_iter()
        .filter(|node| flagged(node, "separator"))
        .collect();
    assert!(!dividers.is_empty(), "the menu has a divider");
    for divider in dividers {
        let names: Vec<_> = divider
            .slots
            .iter()
            .map(|slot| slot.name.as_str())
            .collect();
        assert_eq!(
            names,
            ["separator"],
            "a divider carries nothing but its flag"
        );
        assert!(
            !divider.state.has(fs_core_engine::StateFlag::Disabled),
            "a divider is no disabled line"
        );
    }
}
