//! The block `tile-grid`: the item nodes of its source are tiles of the tile size, laid left to right and then down with no gap, filling
//! the area of the block. The number of tiles that fit is columns times rows (columns = the area width divided by the tile width, at least
//! one); an area lower than one tile still shows one row, clipped to the area height (an area of height 0 shows none); tiles below the area are not shown and the paging slots `count` and `offset` and the scroll work as for a list. A tile is an item:
//! the same selection, press route and slots from the field binds (`title`, `number`, `face`, ...); the binds of the slot `facts` become ONE
//! list slot `facts` with one item per bind in `nth` order (at most 16), built as the `fields` of a detail page.
//!
//! Pattern: Builder (a grid of item nodes over the area).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Node, SlotValue};

use super::build::{Build, slot};
use super::layout::Rect;
use super::record_block::field_path;
use super::records::Record;
use super::refusal::ComposeRefusal;
use super::routes::Scroll;
use crate::description::{BlockPlace, CommandName, Place};

/// The block whose items are laid as tiles.
pub(super) const TILE_GRID: &str = "tile-grid";

/// The slot of a tile that holds the list of fact rows.
pub(super) const FACTS_SLOT: &str = "facts";

fn offset_of(count: u32, size: u32) -> i32 {
    i32::try_from(count.saturating_mul(size)).unwrap_or(i32::MAX)
}

impl Build<'_> {
    /// Adds the tiles of `records` as children of `node`.
    pub(super) fn tile_grid(
        &mut self,
        place: &Place,
        mut node: Node,
        block: &BlockPlace,
        records: &[Record],
        area: Rect,
        command: Option<&(u32, CommandName, bool)>,
    ) -> Result<Node, ComposeRefusal> {
        let (width, height) = self.settings.tile_size;
        if area.height == 0 || area.width == 0 {
            return Ok(node);
        }
        let columns = (area.width / width).max(1);
        let rows = (area.height / height).max(1);
        let fit = usize::try_from(columns.saturating_mul(rows)).unwrap_or(usize::MAX);
        let paged = records.len() > fit;
        let last_first = records.len().saturating_sub(fit);
        let first = self
            .menu
            .scroll
            .get(&place.element)
            .copied()
            .unwrap_or(0)
            .min(last_first);
        if paged {
            let count = i64::try_from(records.len()).unwrap_or(i64::MAX);
            let offset = i64::try_from(first).unwrap_or(i64::MAX);
            node = node
                .with_slot(slot("count")?, SlotValue::Number(count))
                .with_slot(slot("offset")?, SlotValue::Number(offset));
            self.scrolls.insert(
                node.id,
                Scroll {
                    place: place.element.clone(),
                    last_first,
                    page: fit,
                    last_x: 0,
                },
            );
        }
        let columns = usize::try_from(columns).unwrap_or(1);
        for (index, record) in records.iter().skip(first).take(fit).enumerate() {
            let column = u32::try_from(index % columns).unwrap_or(0);
            let row = u32::try_from(index / columns).unwrap_or(0);
            let at = Rect {
                x: area.x + offset_of(column, width),
                y: area.y + offset_of(row, height),
                width,
                height: height.min(area.height),
            };
            let tile = self.item(block, record, at, command)?;
            if paged {
                self.scrolls.insert(
                    tile.id,
                    Scroll {
                        place: place.element.clone(),
                        last_first,
                        page: fit,
                        last_x: 0,
                    },
                );
            }
            node.children.push(tile);
        }
        Ok(node)
    }

    /// Sets the list slot `facts` of a tile from the binds of the slot `facts`; no such bind leaves the tile as it is.
    pub(super) fn tile_facts(
        &mut self,
        node: Node,
        block: &BlockPlace,
        record: &Record,
        at: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let rows: Vec<(u32, &str)> = block
            .binds
            .iter()
            .filter(|bind| bind.slot.as_str() == FACTS_SLOT)
            .filter_map(|bind| field_path(bind).map(|path| (bind.nth, path)))
            .collect();
        if rows.is_empty() {
            return Ok(node);
        }
        let items = self.field_rows(rows, record, at, self.settings.max_facts)?;
        Ok(node.with_slot(slot(FACTS_SLOT)?, SlotValue::List(items)))
    }
}
