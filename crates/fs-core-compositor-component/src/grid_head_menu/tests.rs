//! Rows of the head menu: the order of the entries, the check entries that stay open and the locked last column, the bound.
//!
//! Pattern: Table of cases – each row names one rule of the menu and proves it on a small list of fields.

use super::*;
use crate::grid::GridColumn;

fn field(id: &str, label: &str) -> GridField {
    GridField {
        id: id.into(),
        label: label.into(),
        sortable: true,
    }
}

fn shown(ids: &[&str]) -> Grid {
    Grid {
        columns: ids
            .iter()
            .map(|id| GridColumn {
                id: Some((*id).into()),
                ..GridColumn::new(*id)
            })
            .collect(),
        ..Grid::default()
    }
}

fn words() -> HeadMenuWords {
    HeadMenuWords {
        sort: "Sort".into(),
        ascending: "Sort ascending".into(),
        descending: "Sort descending".into(),
        best_fit: "Best fit".into(),
        reset: "Reset layout".into(),
    }
}

fn check(id: &str, label: &str, checked: bool, locked: bool) -> HeadMenuEntry {
    HeadMenuEntry::Check {
        id: id.into(),
        label: label.into(),
        checked,
        locked,
    }
}

#[test]
fn the_order_is_checks_divider_one_sort_item_divider_best_fit_reset() {
    let fields = [field("name", "Name"), field("city", "City")];
    let got = head_menu(
        &fields,
        &shown(&["name", "city"]),
        true,
        Some(SortOrder::Descending),
        &words(),
    );
    let want = vec![
        check("name", "Name", true, false),
        check("city", "City", true, false),
        HeadMenuEntry::Divider,
        HeadMenuEntry::Submenu {
            label: "Sort".into(),
            entries: vec![
                HeadMenuEntry::Sort {
                    order: SortOrder::Ascending,
                    label: "Sort ascending".into(),
                    selected: false,
                },
                HeadMenuEntry::Sort {
                    order: SortOrder::Descending,
                    label: "Sort descending".into(),
                    selected: true,
                },
            ],
        },
        HeadMenuEntry::Divider,
        HeadMenuEntry::BestFit {
            label: "Best fit".into(),
        },
        HeadMenuEntry::ResetLayout {
            label: "Reset layout".into(),
        },
    ];
    assert_eq!(got, want);
}

#[test]
fn the_last_drawn_column_is_locked_and_only_the_checks_keep_the_menu_open() {
    let fields = [field("name", "Name"), field("city", "City")];
    let got = head_menu(&fields, &shown(&["name"]), true, None, &words());
    assert_eq!(got[0], check("name", "Name", true, true));
    assert_eq!(got[1], check("city", "City", false, false));
    assert!(got[0].stays_open());
    assert!(!HeadMenuEntry::Divider.stays_open());
    let sort = head_menu(&fields, &shown(&["name"]), true, None, &words());
    assert!(
        sort.iter()
            .any(|entry| matches!(entry, HeadMenuEntry::Submenu { .. }) && entry.stays_open()),
        "the sort item opens its submenu and the menu stays"
    );
    assert!(!got.last().is_some_and(HeadMenuEntry::stays_open));
}

#[test]
fn a_column_that_cannot_sort_has_one_divider_before_best_fit_and_reset() {
    let got = head_menu(
        &[field("name", "Name")],
        &shown(&["name"]),
        false,
        None,
        &words(),
    );
    assert_eq!(got.len(), 4);
    assert_eq!(got[1], HeadMenuEntry::Divider);
    assert!(matches!(got[2], HeadMenuEntry::BestFit { .. }));
}

#[test]
fn fields_without_a_checked_id_are_left_out_and_the_menu_has_a_bound() {
    let mut fields = vec![field("Bad Id", "x")];
    let names: Vec<String> = (0..40).map(|i| format!("f{i}")).collect();
    fields.extend(names.iter().map(|n| field(n, n)));
    let got = head_menu(&fields, &shown(&[]), true, None, &words());
    assert_eq!(got.len(), MOST_COLUMNS + 6);
    assert!(got.len() <= MOST_HEAD_MENU);
    assert_eq!(got[MOST_COLUMNS], HeadMenuEntry::More { count: 16 });
    assert!(matches!(
        got.last(),
        Some(HeadMenuEntry::ResetLayout { .. })
    ));
}
