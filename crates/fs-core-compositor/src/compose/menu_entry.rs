//! The ONE builder of a menu line node. The lines of a menu-bar popup (`menu.rs`) and the lines of the head or cell menu
//! (`head_menu_nodes.rs`) are the same block (`menu-entry`) with the same slots and the same states, so the engine draws one look,
//! one padding and one hover for both; only the place of a line and what a press on it does differ, and those stay with the callers.
//!
//! Pattern: Builder (a plain description of a line to its node).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{BlockName, MENU_ENTRY, Node, NodeState, SlotValue, StateFlag};

use super::build::{Build, slot, text};
use super::layout::Rect;
use super::refusal::ComposeRefusal;

/// What one menu line shows. A divider shows nothing else: it carries only the flag `separator`, so it never hovers and is no press target.
#[derive(Clone, Debug, Default)]
pub(super) struct EntryLook<'a> {
    /// The displayed label (none: the line has no label slot).
    pub(super) label: Option<&'a str>,
    /// The shortcut as written.
    pub(super) shortcut: Option<&'a str>,
    /// A divider line.
    pub(super) separator: bool,
    /// The line does nothing (state `Disabled`).
    pub(super) disabled: bool,
    /// The line is checked or selected (state `Selected`).
    pub(super) selected: bool,
    /// A press leaves the menu open (flag `stays-open`).
    pub(super) stays_open: bool,
    /// The line is shown but locked (flag `locked`).
    pub(super) locked: bool,
    /// The line opens a submenu (flag `submenu`).
    pub(super) submenu: bool,
    /// The submenu of the line is shown (flag `open`).
    pub(super) open: bool,
}

impl Build<'_> {
    /// The node of one menu line at `at`, registered as a menu node. Every menu line of every menu goes through here.
    pub(super) fn menu_entry_node(
        &mut self,
        look: &EntryLook<'_>,
        at: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let block = BlockName::parse(MENU_ENTRY).expect("a valid block name");
        let block = self.named(&block)?;
        let mut node = Node::new(self.id(), block, at.geometry()?);
        if look.separator {
            node = node.with_slot(slot("separator")?, SlotValue::Flag(true));
        } else {
            if let Some(label) = look.label {
                node = node.with_slot(slot("label")?, SlotValue::Text(text(label, "label")?));
            }
            if let Some(shortcut) = look.shortcut {
                node = node.with_slot(
                    slot("shortcut")?,
                    SlotValue::Text(text(shortcut, "shortcut")?),
                );
            }
        }
        let mut state = NodeState::default();
        if look.selected {
            state = state.with(StateFlag::Selected);
        }
        if look.disabled {
            state = state.with(StateFlag::Disabled);
        }
        if look.selected || look.disabled {
            node = node.with_state(state);
        }
        for (name, on) in [
            ("stays-open", look.stays_open),
            ("locked", look.locked),
            ("submenu", look.submenu),
            ("open", look.open),
        ] {
            if on {
                node = node.with_slot(slot(name)?, SlotValue::Flag(true));
            }
        }
        self.menu_nodes.insert(node.id);
        Ok(node)
    }
}
