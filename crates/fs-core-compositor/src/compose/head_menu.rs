//! The menu of a column head (a right click on it): the lines "hide this column", "sort ascending", "sort descending" and one line "add
//! column <field>" for every field of the table that is not drawn. The window keeps which head the menu stands at ([`HeadMenu`]); compose
//! draws its lines as menu entries at the pointer and notes, privately, what a press on each line does ([`HeadAction`]) and where it is.
//!
//! Pattern: Command (a line is one action over a column) built by a Builder walk over the table facts.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_component::grid::{Grid, SortOrder};
use fs_core_compositor_component::grid_field::GridField;
use fs_core_compositor_component::grid_head_menu::{HeadMenuEntry, HeadMenuWords, head_menu};
use fs_core_engine::{Node, Point};

use super::build::Build;
use super::copy_cells::CopyScope;
use super::layout::Rect;
use super::menu::SortChoice;
use super::refusal::ComposeRefusal;
use crate::description::ElementId;

/// The head a menu stands at: the table, the field of the column and where the pointer was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadMenu {
    /// The table.
    pub place: ElementId,
    /// The field of the column.
    pub field: String,
    /// Where the menu opens (the pointer).
    pub at: Point,
    /// The key of the row when the right click was on a cell of the body (the menu is the copy menu of that cell, not the menu of the column);
    /// none on a head.
    pub row: Option<String>,
    /// The submenu of the head menu (the sort choice) is open: its lines stand beside the line that opens it.
    pub sub_open: bool,
}

/// What a press on a line of the head menu does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadAction {
    /// The column is hidden.
    Hide(ElementId, String),
    /// The column of a field that was not drawn is added.
    Show(ElementId, String),
    /// The table is sorted by the column.
    Sort(ElementId, SortChoice),
    /// Every drawn column of the table becomes as wide as its widest text.
    BestFit(ElementId),
    /// The text of the cell, its row or its column goes to the clipboard (a person's press only).
    Copy(ElementId, String, String, CopyScope),
    /// The submenu line was pressed: the head menu becomes this one (the submenu opened or closed); the menu stays open.
    Submenu(HeadMenu),
    /// The check of the last drawn column: pressing it changes nothing and the menu stays as it is.
    Locked,
    /// The layout of the person for the table is given up: every column stands as the description gives it.
    Reset(ElementId),
}

/// One line of the head menu before it is a node: its words, what a press does (none: nothing), whether it is checked or selected, and whether it is a divider.
pub(super) struct MenuLine {
    pub(super) label: String,
    pub(super) action: Option<HeadAction>,
    pub(super) on: bool,
    pub(super) divider: bool,
    /// A press leaves the menu open: what the entry of the component says (`HeadMenuEntry::stays_open`), the one rule.
    pub(super) stays_open: bool,
    /// The lines of the submenu this line opens (none for a plain line).
    pub(super) children: Vec<MenuLine>,
}

/// One line of the head menu as the window drew it: what a press does, whether the menu stays open after it, and where the line is (left, top, width, height).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeadLine {
    pub(crate) action: HeadAction,
    pub(crate) stays_open: bool,
    pub(crate) rect: (i32, i32, u32, u32),
}

impl Build<'_> {
    /// The page, and the lines of the open head menu as the last children of its root.
    pub(crate) fn page_with_head_menu(
        &mut self,
        frame: &str,
        navigation: crate::description::Navigation,
        places: &[crate::description::Place],
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let mut root = self.page(frame, navigation, places, area)?;
        root.children.extend(self.head_menu_nodes(area)?);
        Ok(root)
    }

    /// The lines of the head menu, from the ONE builder of the component (`grid_head_menu::head_menu`): a check per field of the table (drawn or
    /// not; pressing it shows or hides the column, except the last one that is drawn, which stays), a divider, and the two sorts of the dragged
    /// column. A line that does nothing carries no action.
    pub(super) fn head_menu_lines(&self, menu: &HeadMenu) -> Vec<MenuLine> {
        let Some(facts) = self.tables.get(&menu.place) else {
            return Vec::new();
        };
        if let Some(row) = menu.row.as_deref() {
            return self.copy_lines(menu, facts, row);
        }
        let shown: Vec<&str> = self
            .heads
            .values()
            .filter(|head| head.place == menu.place)
            .map(|head| head.field.as_str())
            .collect();
        let fields: Vec<GridField> = facts
            .grid
            .columns
            .iter()
            .filter_map(|column| {
                column.layout_id().map(|id| GridField {
                    id: id.to_owned(),
                    label: column.label.clone(),
                    sortable: column.sortable,
                })
            })
            .take(self.settings.max_fields)
            .collect();
        let drawn = Grid {
            columns: facts
                .grid
                .columns
                .iter()
                .filter(|column| column.layout_id().is_some_and(|id| shown.contains(&id)))
                .cloned()
                .collect(),
            ..Grid::default()
        };
        let current = self
            .menu
            .sort
            .get(&menu.place)
            .filter(|choice| choice.field == menu.field)
            .map(|choice| {
                if choice.descending {
                    SortOrder::Descending
                } else {
                    SortOrder::Ascending
                }
            });
        let words = HeadMenuWords {
            sort: self.head_word("head-menu-sort"),
            ascending: self.head_word("head-menu-sort-ascending"),
            descending: self.head_word("head-menu-sort-descending"),
            best_fit: self.head_word("head-menu-best-fit"),
            reset: self.head_word("head-menu-reset"),
        };
        let sortable = fields.iter().any(|f| f.id == menu.field && f.sortable);
        head_menu(&fields, &drawn, sortable, current, &words)
            .into_iter()
            .map(|entry| self.head_menu_line(menu, entry))
            .collect()
    }

    /// One line of the head menu for one entry of the component's builder.
    fn head_menu_line(&self, menu: &HeadMenu, entry: HeadMenuEntry) -> MenuLine {
        let stays_open = entry.stays_open();
        match entry {
            HeadMenuEntry::Check {
                id,
                label,
                checked,
                locked,
            } => MenuLine {
                action: if !checked {
                    Some(HeadAction::Show(menu.place.clone(), id))
                } else if !locked {
                    Some(HeadAction::Hide(menu.place.clone(), id))
                } else {
                    Some(HeadAction::Locked)
                },
                label,
                on: checked,
                divider: false,
                stays_open,
                children: Vec::new(),
            },
            HeadMenuEntry::More { count } => MenuLine {
                label: format!("{} {count}", self.head_word("head-menu-more")),
                action: None,
                on: false,
                divider: false,
                stays_open,
                children: Vec::new(),
            },
            HeadMenuEntry::BestFit { label } => MenuLine {
                label,
                action: Some(HeadAction::BestFit(menu.place.clone())),
                on: false,
                divider: false,
                stays_open,
                children: Vec::new(),
            },
            HeadMenuEntry::ResetLayout { label } => MenuLine {
                label,
                action: Some(HeadAction::Reset(menu.place.clone())),
                on: false,
                divider: false,
                stays_open,
                children: Vec::new(),
            },
            HeadMenuEntry::Divider => MenuLine {
                label: String::new(),
                action: None,
                on: false,
                divider: true,
                stays_open,
                children: Vec::new(),
            },
            HeadMenuEntry::Submenu { label, entries } => MenuLine {
                label,
                action: Some(HeadAction::Submenu(HeadMenu {
                    sub_open: !menu.sub_open,
                    ..menu.clone()
                })),
                on: menu.sub_open,
                divider: false,
                stays_open,
                children: entries
                    .into_iter()
                    .map(|entry| self.head_menu_line(menu, entry))
                    .collect(),
            },
            HeadMenuEntry::Sort {
                order,
                label,
                selected,
            } => MenuLine {
                label,
                action: Some(HeadAction::Sort(
                    menu.place.clone(),
                    SortChoice {
                        field: menu.field.clone(),
                        descending: order == SortOrder::Descending,
                    },
                )),
                on: selected,
                divider: false,
                stays_open,
                children: Vec::new(),
            },
        }
    }
}
