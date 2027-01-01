//! Block places to nodes: one block place is one node (with its title and text slots, the slots bound to a live view, and one item node
//! per record of its source that fits), the route of a press on the node or on an item (an action of the description at the place, or a
//! command binding) and the scroll of a list that does not fit. Part of the builder of `build`.
//!
//! Pattern: Builder (a walk over the description with a counter for opaque node ids).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{DisplayText, Node, NodeState, SlotValue, StateFlag};

use super::build::{Build, slot, text};
use super::layout::Rect;
use super::record_block::shown;
use super::records::Record;
use super::refusal::ComposeRefusal;
use super::routes::{Route, Scroll};
use super::tile_grid::{FACTS_SLOT, TILE_GRID};
use crate::description::{Action, BindFrom, BlockPlace, Place, Trigger};

impl Build<'_> {
    pub(super) fn action_for(&self, place: &Place) -> Option<&Action> {
        self.description.actions.iter().find(|a| {
            a.at.as_ref() == Some(&place.element)
                && matches!(a.trigger, Trigger::Activate | Trigger::Button)
        })
    }

    /// A slot bound to a live view shows the text the view shows now; a view that shows nothing leaves the slot empty. A slot that holds a
    /// flag (a setting of compose) is `true` while the view shows a text and `false` otherwise.
    fn view_slots(&self, mut node: Node, block: &BlockPlace) -> Node {
        for bind in &block.binds {
            let BindFrom::View(view) = &bind.from else {
                continue;
            };
            let shown = self.views.get(view).filter(|shown| !shown.is_empty());
            if self.settings.flag_slots.contains(&bind.slot) {
                node = node.with_slot(bind.slot.clone(), SlotValue::Flag(shown.is_some()));
            } else if let Some(shown) = shown
                && let Ok(shown) = DisplayText::new(shown)
            {
                // A text the display refuses (too long) leaves the slot empty; it never fails the window.
                node = node.with_slot(bind.slot.clone(), SlotValue::Text(shown));
            }
        }
        node
    }

    /// The command a press on the block hands off: the action of the place, else the command a bind names (with the block's source).
    fn command_of(
        &self,
        place: &Place,
        block: &BlockPlace,
    ) -> Option<(u32, crate::description::CommandName, bool)> {
        self.action_for(place)
            .map(|a| (a.source, a.command.clone(), a.confirm))
            .or_else(|| {
                block
                    .binds
                    .iter()
                    .find_map(|bind| match (&bind.from, block.source) {
                        (BindFrom::Command(command), Some(source)) => {
                            Some((source, command.clone(), false))
                        }
                        _ => None,
                    })
            })
    }

    pub(super) fn block(
        &mut self,
        place: &Place,
        block: &BlockPlace,
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let node = self.block_node(place, block, area)?;
        let selected = self
            .action_for(place)
            .is_some_and(|action| super::menu::needs_selection(action.on.as_ref()));
        if selected && let Some(route) = self.routes.get_mut(&node.id) {
            route.needs_selection = true;
        }
        self.typed_value(node, place, block)
    }

    fn block_node(
        &mut self,
        place: &Place,
        block: &BlockPlace,
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        self.current = Some((place.element.clone(), block.source));
        let used = self.named(&block.block)?;
        let mut node = Node::new(self.id(), used.clone(), area.geometry()?);
        node = self.with_parts(node, &used)?;
        if self.settings.typing_blocks.contains(&block.block) {
            self.focusables.insert(node.id, place.element.clone());
            self.focus_order.push(place.element.clone());
            if self.menu.focus.as_ref() == Some(&place.element) {
                node = node.with_state(NodeState::default().with(StateFlag::Focused));
            }
        }
        // A typing block (the form row) words itself with the ONE slot `label` (set by `typing`), never `title`.
        let typing = self.settings.typing_blocks.contains(&block.block);
        for (key, name) in [(&block.title, "title"), (&block.text, "text")] {
            if typing && name == "title" {
                continue;
            }
            if let Some(shown) = key.as_ref().and_then(|key| self.message(key)) {
                node = node.with_slot(slot(name)?, SlotValue::Text(text(shown, name)?));
            }
        }
        node = self.view_slots(node, block);
        let command = self.command_of(place, block);
        let Some(source) = block.source else {
            return Ok(self.route_of(node, None, command));
        };
        let items = self
            .records
            .get(usize::try_from(source).unwrap_or(0).wrapping_sub(1));
        let Some(records) = items else {
            return Ok(self.route_of(node, None, command));
        };
        if self.settings.single_record_blocks.contains(&block.block) {
            // The record of the window's selection when the source has it (the detail follows the selected row of the list), else the first.
            let chosen = self
                .menu
                .selection
                .as_ref()
                .and_then(|id| records.iter().find(|record| record.id.as_ref() == Some(id)))
                .or_else(|| records.first());
            if let Some(record) = chosen {
                node = self.record_slots(node, block, record, area)?;
            }
            return Ok(self.route_of(node, None, command));
        }
        if self.settings.record_list_blocks.contains(&block.block) {
            node = self.record_list(node, block, records, area)?;
            return Ok(self.route_of(node, None, command));
        }
        if self.settings.table_blocks.contains(&block.block) {
            node = self.table_block(node, block, records, area)?;
            return Ok(self.route_of(node, None, command));
        }
        if block.block.as_str() == TILE_GRID {
            node = self.tile_grid(place, node, block, records, area, command.as_ref())?;
            return Ok(self.route_of(node, None, command));
        }
        let fit = (area.height / self.settings.item_height) as usize;
        // The items that do not fit are scrolled: the window keeps the first shown item of this place (never past the last page).
        let last_first = records.len().saturating_sub(fit);
        let first = self
            .menu
            .scroll
            .get(&place.element)
            .copied()
            .unwrap_or(0)
            .min(last_first);
        if records.len() > fit {
            let count = i64::try_from(records.len()).unwrap_or(i64::MAX);
            let offset = i64::try_from(first).unwrap_or(i64::MAX);
            node = node
                .with_slot(slot("count")?, SlotValue::Number(count))
                .with_slot(slot("offset")?, SlotValue::Number(offset));
            self.note_scroll(node.id, &place.element, last_first, fit);
        }
        for (index, record) in records.iter().skip(first).take(fit).enumerate() {
            let at = Rect {
                y: area.y
                    + i32::try_from(
                        u32::try_from(index)
                            .unwrap_or(u32::MAX)
                            .saturating_mul(self.settings.item_height),
                    )
                    .unwrap_or(i32::MAX),
                height: self.settings.item_height,
                ..area
            };
            let item = self.item(block, record, at, command.as_ref())?;
            if records.len() > fit {
                self.note_scroll(item.id, &place.element, last_first, fit);
            }
            node.children.push(item);
        }
        Ok(self.route_of(node, None, command))
    }

    /// A node of a list that does not fit scrolls its place (only vertically).
    fn note_scroll(
        &mut self,
        node: fs_core_engine::NodeId,
        place: &crate::description::ElementId,
        last_first: usize,
        page: usize,
    ) {
        self.scrolls.insert(
            node,
            Scroll {
                place: place.clone(),
                last_first,
                page,
                last_x: 0,
            },
        );
    }

    pub(super) fn item(
        &mut self,
        block: &BlockPlace,
        record: &Record,
        at: Rect,
        command: Option<&(u32, crate::description::CommandName, bool)>,
    ) -> Result<Node, ComposeRefusal> {
        let block_name = self
            .settings
            .item_blocks
            .get(&block.block)
            .unwrap_or(&self.settings.item_block)
            .clone();
        let block_name = self.named(&block_name)?;
        let mut node = Node::new(self.id(), block_name, at.geometry()?);
        let tile = block.block.as_str() == TILE_GRID;
        for bind in &block.binds {
            let BindFrom::Field { path, .. } = &bind.from else {
                continue;
            };
            if tile && bind.slot.as_str() == FACTS_SLOT {
                continue;
            }
            if let Some(value) = shown(record.fields.get(path.as_str()), path.as_str())? {
                node = node.with_slot(bind.slot.clone(), value);
            }
        }
        if tile {
            node = self.tile_facts(node, block, record, at)?;
        }
        if let Some(id) = &record.id {
            self.items.insert(node.id, id.clone());
            if self.menu.selection.as_ref() == Some(id) {
                node = node.with_state(NodeState::default().with(StateFlag::Selected));
            }
        }
        // A record without an id has no route: a press on its item hands nothing.
        let command = command.filter(|_| record.id.is_some());
        Ok(self.route_of(node, record.id.clone(), command.cloned()))
    }

    pub(super) fn route_of(
        &mut self,
        node: Node,
        record: Option<fs_core_value::Reference>,
        command: Option<(u32, crate::description::CommandName, bool)>,
    ) -> Node {
        if let Some((source, command, confirm)) = command {
            // An item with a record carries the record; the block itself (no record) is a route only when it has no items.
            if record.is_some() || node.children.is_empty() {
                self.routes.insert(
                    node.id,
                    Route {
                        source,
                        record,
                        command,
                        confirm,
                        needs_selection: false,
                        shell: None,
                    },
                );
            }
        }
        node
    }
}
