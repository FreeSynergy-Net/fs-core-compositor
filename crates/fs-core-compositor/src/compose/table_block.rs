//! A block that shows its records as a table: the text slot `caption` (the block's `title` message), the list slot `columns` (one item
//! node per bind of the slot `cells` in `nth` order, at most the field cap, with the text slot `label` = the field name) and the list slot
//! `rows` (one item node per record, at most the item cap and the cell ceiling of the whole table (rows are cut first), each with the list slot `cells` of one node per column holding the text slot
//! `label` = the displayed value). No item children and no paging slots.
//!
//! Pattern: Builder (records to the column and row lists of one node).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{BlockName, Node, NodeState, SlotValue, StateFlag};

use fs_core_compositor_component::grid::{GridColumn, GridRow};

use super::build::{Build, slot, text};
use super::columns::CellRect;
use super::copy_cells::secret_fields;
use super::layout::Rect;
use super::pointer::Head;
use super::record_block::field_path;
use super::records::Record;
use super::refusal::ComposeRefusal;
use super::routes::Scroll;
use super::settings::ComposeSettings;
use super::settings_caps::CELLS_CODE_CEILING;
use super::table_scroll::{Sideways, column_widths, scroll_slots};
use crate::description::BlockPlace;

/// The slot of a bind that makes a column.
const CELLS_SLOT: &str = "cells";

impl Build<'_> {
    /// Sets the slots `caption`, `columns` and `rows` of `node` from `records`.
    pub(super) fn table_block(
        &mut self,
        mut node: Node,
        block: &BlockPlace,
        records: &[Record],
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        if let Some(shown) = block.title.as_ref().and_then(|key| self.message(key)) {
            node = node.with_slot(slot("caption")?, SlotValue::Text(text(shown, "caption")?));
        }
        let mut paths: Vec<(u32, &str)> = block
            .binds
            .iter()
            .filter(|bind| bind.slot.as_str() == CELLS_SLOT)
            .filter_map(|bind| field_path(bind).map(|path| (bind.nth, path)))
            .collect();
        paths.sort_by_key(|(nth, _)| *nth);
        paths.truncate(self.settings.max_fields);
        let item_block = self.settings.item_block.clone();
        let item_block = self.named(&item_block)?;
        let layout = self.grid_layout_of(block);
        let bound: Vec<&str> = paths.iter().map(|(_, path)| *path).collect();
        // a person may add the fields of the object that the block binds no column to, through a layout of the grid
        let extras = if layout.is_some() {
            self.extra_fields(&bound, records)
        } else {
            Vec::new()
        };
        let fields: Vec<&str> = bound
            .iter()
            .copied()
            .chain(extras.iter().map(String::as_str))
            .collect();
        let order = self.table_order(&fields, records);
        let shown = order
            .len()
            .min(rows_allowed(self.settings.max_items, fields.len()));
        let grid = self.table_grid(&fields, bound.len(), records, &order[..shown]);
        let before = grid.clone();
        let secret = secret_fields(&fields, records);
        let (grid, effective) = self.person_layout(layout.as_ref(), grid, &extras);
        let widths = column_widths(&grid.columns, area.width, self.settings.min_column_width);
        let place_key = self.current.as_ref().map(|(element, _)| element.clone());
        let asked = place_key
            .as_ref()
            .and_then(|element| self.menu.scroll_x.get(element))
            .copied()
            .unwrap_or(0);
        let sideways = Sideways::of(&widths, area.width, asked);
        let columns =
            self.head_nodes(&grid.columns, &widths, sideways.offset, &item_block, area)?;
        // the rows that do not fit below the heads are scrolled like the items of a list: the window keeps the first row shown
        let fit = (area.height / self.settings.item_height).saturating_sub(1) as usize;
        let last_first = grid.rows.len().saturating_sub(fit);
        let first = place_key
            .as_ref()
            .and_then(|element| self.menu.scroll.get(element))
            .copied()
            .unwrap_or(0)
            .min(last_first);
        let scroll = place_key.map(|place| Scroll {
            place,
            last_first,
            page: fit,
            last_x: sideways.most,
        });
        let more_rows = grid.rows.len() > fit;
        let active = scroll.filter(|_| more_rows || sideways.scrolls());
        let (rows, cells) = self.row_nodes(
            &grid.rows[first.min(grid.rows.len())..],
            records,
            (&columns, &item_block, &grid.columns),
            (area, fit),
            active.as_ref(),
        )?;
        self.note_table(
            block,
            before,
            effective,
            node.id,
            super::columns::CopyFacts {
                secret,
                cells,
                cut: order.len() > shown,
            },
        );
        if let Some(scroll) = active.as_ref() {
            self.scrolls.insert(node.id, scroll.clone());
            for head in &columns {
                self.scrolls.insert(head.id, scroll.clone());
            }
        }
        node = self.with_drag_slots(node, &grid.columns, &columns, area)?;
        node = scroll_slots(
            node,
            &sideways,
            more_rows.then_some((grid.rows.len(), first)),
        )?;
        Ok(node
            .with_slot(slot("columns")?, SlotValue::List(columns))
            .with_slot(slot("rows")?, SlotValue::List(rows)))
    }

    /// The row nodes of the table: at most `fit` of `shown` (the rows from the first one shown), each under the heads, with a cell under every head.
    fn row_nodes(
        &mut self,
        shown: &[GridRow],
        records: &[Record],
        (columns, item_block, grid_columns): (&[Node], &BlockName, &[GridColumn]),
        (area, fit): (Rect, usize),
        active: Option<&Scroll>,
    ) -> Result<(Vec<Node>, Vec<CellRect>), ComposeRefusal> {
        let mut rows = Vec::new();
        let mut rects = Vec::new();
        for grid_row in shown.iter().take(fit) {
            // each row has its own place below the header row, as a list item has, so that an engine can hit-test it
            let offset = self
                .settings
                .item_height
                .saturating_mul(u32::try_from(rows.len() + 1).unwrap_or(u32::MAX));
            let place = Rect {
                y: area.y + i32::try_from(offset).unwrap_or(i32::MAX),
                height: self.settings.item_height,
                ..area
            };
            // a cell stands under the head of its column: the same left edge and width, the height of the row
            let mut cells = Vec::new();
            for ((value, head), column) in grid_row.cells.iter().zip(columns).zip(grid_columns) {
                let cell = Rect {
                    x: head.geometry.x(),
                    width: head.geometry.width(),
                    ..place
                };
                if let Some(field) = column.id.as_ref() {
                    rects.push(CellRect {
                        row: grid_row.key.clone(),
                        field: field.clone(),
                        rect: (cell.x, cell.y, cell.width, cell.height),
                    });
                }
                cells.push(
                    Node::new(self.id(), item_block.clone(), cell.geometry()?)
                        .with_slot(slot("label")?, SlotValue::Text(text(value, "cell")?)),
                );
            }
            if let Some(scroll) = active {
                for cell in &cells {
                    self.scrolls.insert(cell.id, scroll.clone());
                }
            }
            let mut row = Node::new(self.id(), item_block.clone(), place.geometry()?)
                .with_slot(slot(CELLS_SLOT)?, SlotValue::List(cells));
            // a row that shows a record is an item like a list item: a press on it selects the record (the engine reports the row node)
            let record = grid_row
                .key
                .parse::<usize>()
                .ok()
                .and_then(|at| records.get(at));
            if let Some(id) = record.and_then(|record| record.id.as_ref()) {
                self.items.insert(row.id, id.clone());
                if self.menu.selection.as_ref() == Some(id) {
                    row = row.with_state(NodeState::default().with(StateFlag::Selected));
                }
            }
            if let Some(scroll) = active {
                self.scrolls.insert(row.id, scroll.clone());
            }
            rows.push(row);
        }
        Ok((rows, rects))
    }

    /// The nodes of the heads of the columns, each at its own place (the width the column is drawn at, one item high), with the order mark of the
    /// sorted one; every head of a column that has a field can be pressed to sort by it.
    fn head_nodes(
        &mut self,
        grid_columns: &[GridColumn],
        widths: &[u32],
        shift: u32,
        item_block: &BlockName,
        area: Rect,
    ) -> Result<Vec<Node>, ComposeRefusal> {
        let place = self.current.as_ref().map(|(element, _)| element.clone());
        let head_height = self.settings.item_height;
        let mut left = area
            .x
            .saturating_sub(i32::try_from(shift).unwrap_or(i32::MAX));
        let mut columns = Vec::new();
        for (index, (column, width)) in grid_columns.iter().zip(widths.iter().copied()).enumerate()
        {
            let head = Rect {
                x: left,
                width,
                height: head_height,
                ..area
            };
            left = left.saturating_add(i32::try_from(width).unwrap_or(i32::MAX));
            let mut node = Node::new(self.id(), item_block.clone(), head.geometry()?).with_slot(
                slot("label")?,
                SlotValue::Text(text(&column.label, "label")?),
            );
            node = super::sort_icons::with_order(node, column, self.settings)?;
            if let (Some(place), Some(field)) = (&place, column.id.as_deref()) {
                self.heads.insert(
                    node.id,
                    Head {
                        place: place.clone(),
                        field: field.to_owned(),
                        index: u32::try_from(index).unwrap_or(u32::MAX),
                        rect: (head.x, head.y, head.width, head.height),
                    },
                );
            }
            columns.push(node);
        }
        Ok(columns)
    }
}

impl ComposeSettings {
    /// The least width of a column in pixels (the heads and the border drag keep to it); default 96: the title text of a head, its sort arrow and
    /// the padding. The stored layout value has its own floor (`fs_object_grid_layout::MIN_PX`); this one is what the window shows.
    #[must_use]
    pub fn with_min_column_width(mut self, pixels: u32) -> Self {
        self.min_column_width = pixels.max(fs_object_grid_layout::MIN_PX);
        self
    }

    /// With the blocks that show their records as a table (slots `caption`, `columns`, `rows`) instead of item children. Default: `table`.
    #[must_use]
    pub fn with_table_blocks(mut self, blocks: Vec<BlockName>) -> Self {
        self.table_blocks = blocks;
        self
    }
}

/// The rows a table may show: at most the item cap, and never more cells (rows times columns) than the code ceiling; rows are cut first.
fn rows_allowed(max_items: usize, columns: usize) -> usize {
    max_items.min(CELLS_CODE_CEILING / columns.max(1))
}

#[cfg(test)]
mod tests {
    use super::{CELLS_CODE_CEILING, rows_allowed};

    #[test]
    fn rows_are_cut_first_at_the_cell_ceiling() {
        assert_eq!(
            rows_allowed(200, 3),
            200,
            "the item cap rules a small table"
        );
        assert_eq!(rows_allowed(4096, 64), 1024, "64 columns leave 1024 rows");
        assert_eq!(
            rows_allowed(4096, 0),
            4096,
            "no column is no division by zero"
        );
        assert!(
            rows_allowed(4096, 64) * 64 <= CELLS_CODE_CEILING,
            "the ceiling holds"
        );
    }
}
