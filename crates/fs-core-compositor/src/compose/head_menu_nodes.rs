//! The nodes of the open head menu: its lines as menu entry nodes, one row each below the pointer (moved up and left so that the menu stays
//! inside the window), and the lines of an open submenu in a column beside the line that opens it. A press on a line is noted in `head_lines`.
//!
//! Pattern: Builder (lines and places to nodes and the private press table).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{MENU_ENTRY, Node, NodeState, Point, SlotValue, StateFlag};

use super::build::{Build, slot, text};
use super::head_menu::{HeadAction, HeadLine, MenuLine};
use super::layout::Rect;
use super::refusal::ComposeRefusal;

/// `at` kept inside `start .. start + room` for a part of size `need`.
fn clamp(at: i32, start: i32, room: u32, need: u32) -> i32 {
    let last = i64::from(start) + i64::from(room) - i64::from(need);
    i32::try_from(i64::from(at).min(last).max(i64::from(start))).unwrap_or(start)
}

fn rows(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

impl Build<'_> {
    /// The lines of the head menu as menu entry nodes; none when no menu is open or its table is gone (a layout changed under it). A checked
    /// or selected line carries the state `Selected`, a divider the flag `separator`, a line that does nothing the state `Disabled`, a line
    /// that opens a submenu the flag `submenu` (and `open` while its lines are shown).
    pub(crate) fn head_menu_nodes(&mut self, area: Rect) -> Result<Vec<Node>, ComposeRefusal> {
        let Some(menu) = self.menu.head_menu.clone() else {
            return Ok(Vec::new());
        };
        let lines = self.head_menu_lines(&menu);
        let (height, width) = (self.settings.menu_height, self.settings.menu_panel_width);
        let origin = Point {
            x: clamp(menu.at.x, area.x, area.width, width),
            y: clamp(
                menu.at.y,
                area.y,
                area.height,
                height.saturating_mul(rows(lines.len())),
            ),
        };
        let row_at = |x: i32, y: i32, index: usize| Rect {
            x,
            y: y.saturating_add(
                i32::try_from(height.saturating_mul(rows(index))).unwrap_or(i32::MAX),
            ),
            width,
            height,
        };
        let mut placed: Vec<(MenuLine, Rect)> = Vec::new();
        let mut beside: Vec<(MenuLine, Rect)> = Vec::new();
        for (index, mut line) in lines.into_iter().enumerate() {
            let children = std::mem::take(&mut line.children);
            let at = row_at(origin.x, origin.y, index);
            if menu.sub_open && !children.is_empty() {
                // the submenu stands right of the panel, or left of it when there is no room, level with the line that opens it
                let right = origin
                    .x
                    .saturating_add(i32::try_from(width).unwrap_or(i32::MAX));
                let x = if i64::from(right) + i64::from(width)
                    <= i64::from(area.x) + i64::from(area.width)
                {
                    right
                } else {
                    clamp(
                        origin.x.saturating_sub(i32::try_from(width).unwrap_or(0)),
                        area.x,
                        area.width,
                        width,
                    )
                };
                let y = clamp(
                    at.y,
                    area.y,
                    area.height,
                    height.saturating_mul(rows(children.len())),
                );
                for (child_index, child) in children.into_iter().enumerate() {
                    beside.push((child, row_at(x, y, child_index)));
                }
            }
            placed.push((line, at));
        }
        placed.extend(beside);
        let block = fs_core_engine::BlockName::parse(MENU_ENTRY).expect("a valid block name");
        let block = self.named(&block)?;
        let mut nodes = Vec::new();
        for (line, at) in placed {
            nodes.push(self.head_menu_node(&block, line, at, &menu)?);
        }
        Ok(nodes)
    }

    fn head_menu_node(
        &mut self,
        block: &fs_core_engine::BlockName,
        line: MenuLine,
        at: Rect,
        menu: &super::head_menu::HeadMenu,
    ) -> Result<Node, ComposeRefusal> {
        let locked = matches!(line.action, Some(HeadAction::Locked));
        let opens = matches!(line.action, Some(HeadAction::Submenu(_)));
        let mut node = Node::new(self.id(), block.clone(), at.geometry()?);
        if line.divider {
            node = node.with_slot(slot("separator")?, SlotValue::Flag(true));
        } else {
            node = node.with_slot(slot("label")?, SlotValue::Text(text(&line.label, "label")?));
            let mut state = NodeState::default();
            if line.on {
                state = state.with(StateFlag::Selected);
            }
            if line.action.is_none() || locked {
                state = state.with(StateFlag::Disabled);
            }
            node = node.with_state(state);
            if line.stays_open {
                node = node.with_slot(slot("stays-open")?, SlotValue::Flag(true));
            }
            if locked {
                node = node.with_slot(slot("locked")?, SlotValue::Flag(true));
            }
            if opens {
                node = node.with_slot(slot("submenu")?, SlotValue::Flag(true));
                if menu.sub_open {
                    node = node.with_slot(slot("open")?, SlotValue::Flag(true));
                }
            }
        }
        self.menu_nodes.insert(node.id);
        if let Some(action) = line.action {
            self.head_lines.push(HeadLine {
                action,
                stays_open: line.stays_open,
                rect: (at.x, at.y, at.width, at.height),
            });
        }
        Ok(node)
    }
}
