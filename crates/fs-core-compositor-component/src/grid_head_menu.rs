//! The menu of a column head: the fields of the kind as check entries (shown or hidden), a divider, ONE sort item with the two directions in its submenu, a divider, best fit and reset.
//!
//! The order of one head menu, for every engine: the check entries, `More` when fields are cut, a divider, the sort entries (a choice: the one that is the order now is marked), a divider, best fit, reset the layout; when the slot `head-menu` also binds commands, one more divider and then those commands. The check entries keep the menu OPEN after a press ([`HeadMenuEntry::stays_open`]), so several columns are switched in one go; the last drawn column is `locked` (it cannot be unchecked). Nothing is dropped silently: fields past the bound of the checks are one `More` entry that says how many.
//!
//! Pattern: Builder – a pure walk over the fields and the grid the person sees makes the ordered entries; the compositor binds a command to each.

use crate::grid::{Grid, MOST_COLUMNS, SortOrder};
use crate::grid_field::GridField;

/// The most entries of a head menu: the checks ([`MOST_COLUMNS`]), the `More` entry, the divider and the two directions fit with room to spare.
pub const MOST_HEAD_MENU: usize = 32;

/// The words of the two sort entries. The caller resolves them from its text objects, so they are translatable; this crate holds no text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeadMenuWords {
    /// The entry that opens the sort choice (one item; its submenu holds both directions).
    pub sort: String,
    /// The entry that sorts ascending.
    pub ascending: String,
    /// The entry that sorts descending.
    pub descending: String,
    /// The entry that fits every drawn column to its widest cell.
    pub best_fit: String,
    /// The entry that resets the layout of the person (the stored layout is deleted).
    pub reset: String,
}

/// One entry of the menu of a head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadMenuEntry {
    /// A field as a check entry: `checked` = the column is drawn now; pressing it shows or hides the column.
    Check {
        /// The field id (the column id of a layout).
        id: String,
        /// The words of the field.
        label: String,
        /// The column is drawn now.
        checked: bool,
        /// The last drawn column: it cannot be unchecked (a grid keeps at least one column).
        locked: bool,
    },
    /// More fields exist than the checks hold (the list is cut at [`MOST_COLUMNS`], never silently): this entry says how many are left out.
    More {
        /// The number of fields left out.
        count: usize,
    },
    /// A line between the fields and the sort entries.
    Divider,
    /// One entry that opens a submenu of its own (the sort: one item, both directions below it). Pressing it opens or closes the submenu and the
    /// menu stays open.
    Submenu {
        /// The words of the entry.
        label: String,
        /// The entries of the submenu, in order.
        entries: Vec<HeadMenuEntry>,
    },
    /// A sort direction; `selected` = the list is sorted so by this column now.
    Sort {
        /// The direction.
        order: SortOrder,
        /// The words of the entry.
        label: String,
        /// This is the order now.
        selected: bool,
    },
    /// Fit every drawn column to its widest cell (the engine measures each, [`crate::grid_layout::best_fit`] stores it).
    BestFit {
        /// The words of the entry.
        label: String,
    },
    /// Reset the layout of the person: the stored layout is deleted ([`crate::grid_layout::reset`] is the empty layout, its text is empty).
    ResetLayout {
        /// The words of the entry.
        label: String,
    },
}

impl HeadMenuEntry {
    /// A press on this entry leaves the menu open (the check entries): the person switches several columns in one go. The menu closes on any other
    /// press, on Escape and when the focus is lost.
    pub fn stays_open(&self) -> bool {
        matches!(self, Self::Check { .. } | Self::Submenu { .. })
    }
}

/// The entries of the head menu of a column: one check entry per field (in the order of the fields, at most [`MOST_COLUMNS`]), and, when the column
/// is sortable, a divider and the two directions. `shown` is the grid the person sees now (hidden columns already gone), `current` the order the list
/// is sorted by this column now.
pub fn head_menu(
    fields: &[GridField],
    shown: &Grid,
    sortable: bool,
    current: Option<SortOrder>,
    words: &HeadMenuWords,
) -> Vec<HeadMenuEntry> {
    let usable: Vec<&GridField> = fields.iter().filter(|f| f.column().is_some()).collect();
    let drawn = |f: &GridField| {
        shown
            .columns
            .iter()
            .any(|c| c.layout_id() == Some(f.id.as_str()))
    };
    let last_drawn = shown.columns.len() <= 1;
    let mut out: Vec<HeadMenuEntry> = usable
        .iter()
        .take(MOST_COLUMNS)
        .map(|f| HeadMenuEntry::Check {
            id: f.id.clone(),
            label: f.label.clone(),
            checked: drawn(f),
            locked: drawn(f) && last_drawn,
        })
        .collect();
    if usable.len() > MOST_COLUMNS {
        out.push(HeadMenuEntry::More {
            count: usable.len() - MOST_COLUMNS,
        });
    }
    if sortable {
        out.push(HeadMenuEntry::Divider);
        out.push(HeadMenuEntry::Submenu {
            label: words.sort.clone(),
            entries: [
                (SortOrder::Ascending, &words.ascending),
                (SortOrder::Descending, &words.descending),
            ]
            .into_iter()
            .map(|(order, label)| HeadMenuEntry::Sort {
                order,
                label: label.clone(),
                selected: current == Some(order),
            })
            .collect(),
        });
    }
    out.push(HeadMenuEntry::Divider);
    out.push(HeadMenuEntry::BestFit {
        label: words.best_fit.clone(),
    });
    out.push(HeadMenuEntry::ResetLayout {
        label: words.reset.clone(),
    });
    out
}

#[cfg(test)]
mod tests;
