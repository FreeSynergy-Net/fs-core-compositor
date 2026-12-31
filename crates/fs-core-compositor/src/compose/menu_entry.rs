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

/// One property of a menu line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EntryFlag {
    /// A divider line: it carries only the flag `separator`, so it never hovers and is no press target.
    Separator,
    /// The line does nothing (state `Disabled`).
    Disabled,
    /// The line is checked or selected (state `Selected`).
    Selected,
    /// A press leaves the menu open (flag `stays-open`).
    StaysOpen,
    /// The line is shown but locked (flag `locked`).
    Locked,
    /// The line opens a submenu (flag `submenu`).
    Submenu,
    /// The submenu of the line is shown (flag `open`).
    Open,
}

/// What one menu line shows.
#[derive(Clone, Debug, Default)]
pub(super) struct EntryLook<'a> {
    /// The displayed label (none: the line has no label slot).
    pub(super) label: Option<&'a str>,
    /// The shortcut as written.
    pub(super) shortcut: Option<&'a str>,
    /// The properties of the line.
    pub(super) flags: Vec<EntryFlag>,
}

impl EntryLook<'_> {
    fn has(&self, flag: EntryFlag) -> bool {
        self.flags.contains(&flag)
    }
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
        if look.has(EntryFlag::Separator) {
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
        if look.has(EntryFlag::Selected) {
            state = state.with(StateFlag::Selected);
        }
        if look.has(EntryFlag::Disabled) {
            state = state.with(StateFlag::Disabled);
        }
        if look.has(EntryFlag::Selected) || look.has(EntryFlag::Disabled) {
            node = node.with_state(state);
        }
        for (name, flag) in [
            ("stays-open", EntryFlag::StaysOpen),
            ("locked", EntryFlag::Locked),
            ("submenu", EntryFlag::Submenu),
            ("open", EntryFlag::Open),
        ] {
            if look.has(flag) {
                node = node.with_slot(slot(name)?, SlotValue::Flag(true));
            }
        }
        self.menu_nodes.insert(node.id);
        Ok(node)
    }
}
