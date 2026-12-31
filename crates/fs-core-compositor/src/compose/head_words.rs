//! The words of the head menu and of the copy menu of a cell: the shared text of a key, else the English default (never a blank line).
//! The lines of the copy menu are built here too.
//!
//! Pattern: Lookup table of defaults.
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::build::Build;
use super::copy_cells::CopyScope;
use super::head_menu::{HeadAction, HeadMenu, MenuLine};

impl Build<'_> {
    /// The lines of the copy menu of a cell (the text of each copy is built here only to decide whether the line works: the rows are capped by
    /// the window, so three small builds cost no more than the draw of the menu): copy the cell, its row, its column. A line whose copy is empty (a secret cell, no row) does nothing.
    pub(super) fn copy_lines(
        &self,
        menu: &HeadMenu,
        facts: &super::columns::TableFacts,
        row: &str,
    ) -> Vec<MenuLine> {
        [
            ("cell-menu-copy-cell", CopyScope::Cell),
            ("cell-menu-copy-row", CopyScope::Row),
            ("cell-menu-copy-column", CopyScope::Column),
        ]
        .into_iter()
        .map(|(key, scope)| MenuLine {
            // a table cut at the cap copies the shown lines only: the column line says so
            label: if facts.copy.cut && scope == CopyScope::Column {
                format!(
                    "{} {}",
                    self.head_word(key),
                    self.head_word("cell-menu-copy-cut")
                )
            } else {
                self.head_word(key)
            },
            action: facts.copy_text(row, &menu.field, scope).map(|_| {
                HeadAction::Copy(
                    menu.place.clone(),
                    row.to_owned(),
                    menu.field.clone(),
                    scope,
                )
            }),
            on: false,
            divider: false,
            stays_open: false,
            children: Vec::new(),
        })
        .collect()
    }

    /// The text of a line word: the shared text, else the key itself (never blank).
    pub(super) fn head_word(&self, key: &str) -> String {
        crate::description::Name::parse(key)
            .and_then(|name| {
                self.settings
                    .shared_texts
                    .lookup(&name, &self.settings.language)
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| super::head_words::default_word(key).to_owned())
    }
}

/// The English words of the head menu when no shared text gives them (a key without a word is its own text, never blank).
pub(super) fn default_word(key: &str) -> &str {
    match key {
        "head-menu-sort" => "Sort",
        "head-menu-sort-ascending" => "Sort ascending",
        "head-menu-sort-descending" => "Sort descending",
        "head-menu-best-fit" => "Best fit",
        "head-menu-reset" => "Reset layout",
        "cell-menu-copy-cell" => "Copy cell",
        "cell-menu-copy-row" => "Copy row",
        "cell-menu-copy-column" => "Copy column",
        "cell-menu-copy-cut" => "(shown lines only)",
        "head-menu-more" => "More columns",
        other => other,
    }
}
