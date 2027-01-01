//! The private routes of a composed window: which record, source and command an opaque node stands for. They never leave the
//! compositor; the scene holds only the node ids.
//!
//! Pattern: Value objects (a route per node, one map per window).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{HashMap, HashSet};

use fs_core_engine::{NodeId, Scene};
use fs_core_value::Reference;
use fs_object_shortcut::Shortcut;

use super::columns::TableFacts;
use super::note::ComposeNote;
use super::pointer::{Divider, Head};
use crate::description::{CommandName, ElementId};

/// What a press on a node means: a command of a source, on a record when the node shows one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Route {
    pub(crate) source: u32,
    pub(crate) record: Option<Reference>,
    pub(crate) command: CommandName,
    pub(crate) confirm: bool,
    /// The line is only valid while something is selected: checked again when the press arrives.
    pub(crate) needs_selection: bool,
    /// The word of the shell a standard line stands for (no source behind the command).
    pub(crate) shell: Option<super::shell_words::ShellWord>,
}

/// The place a node of a list that does not fit scrolls, and how far it can scroll (the index of the first item of the last page).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scroll {
    pub(crate) place: ElementId,
    pub(crate) last_first: usize,
    /// How many items one page shows (what a page key moves by).
    pub(crate) page: usize,
    /// How far a table can be scrolled sideways, in pixels (0: not at all).
    pub(crate) last_x: u32,
}

/// A typing place that carries a field of a record: what a press of a button hands to the sink as a parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InputField {
    pub(crate) place: ElementId,
    pub(crate) field: String,
    /// The value the record showed before anything was typed.
    pub(crate) shown: Option<String>,
}

/// What compose collects next to the scene, privately: the maps from an opaque node to what it stands for.
#[derive(Debug, Default)]
pub(crate) struct Indexes {
    pub(crate) routes: HashMap<NodeId, Route>,
    pub(crate) openers: HashMap<NodeId, Vec<ElementId>>,
    pub(crate) menu_nodes: HashSet<NodeId>,
    pub(crate) shortcuts: HashMap<Shortcut, Route>,
    pub(crate) focusables: HashMap<NodeId, ElementId>,
    pub(crate) focus_order: Vec<ElementId>,
    pub(crate) inputs: Vec<InputField>,
    pub(crate) items: HashMap<NodeId, Reference>,
    pub(crate) scrolls: HashMap<NodeId, Scroll>,
    pub(crate) heads: HashMap<NodeId, Head>,
    pub(crate) head_lines: Vec<super::head_menu::HeadLine>,
    pub(crate) dividers: Vec<Divider>,
    pub(crate) tables: HashMap<ElementId, TableFacts>,
    pub(crate) notes: Vec<ComposeNote>,
}

/// A composed window: the scene (what the engine gets) and the private routes (what only the compositor keeps).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composed {
    scene: Scene,
    routes: HashMap<NodeId, Route>,
    openers: HashMap<NodeId, Vec<ElementId>>,
    menu_nodes: HashSet<NodeId>,
    shortcuts: HashMap<Shortcut, Route>,
    focusables: HashMap<NodeId, ElementId>,
    focus_order: Vec<ElementId>,
    inputs: Vec<InputField>,
    items: HashMap<NodeId, Reference>,
    scrolls: HashMap<NodeId, Scroll>,
    pub(super) heads: HashMap<NodeId, Head>,
    pub(super) head_lines: Vec<super::head_menu::HeadLine>,
    pub(super) dividers: Vec<Divider>,
    pub(super) tables: HashMap<ElementId, TableFacts>,
    notes: Vec<ComposeNote>,
}

impl Composed {
    pub(crate) fn new(scene: Scene, indexes: Indexes) -> Self {
        Self {
            scene,
            routes: indexes.routes,
            openers: indexes.openers,
            menu_nodes: indexes.menu_nodes,
            shortcuts: indexes.shortcuts,
            focusables: indexes.focusables,
            focus_order: indexes.focus_order,
            inputs: indexes.inputs,
            items: indexes.items,
            scrolls: indexes.scrolls,
            heads: indexes.heads,
            head_lines: indexes.head_lines,
            dividers: indexes.dividers,
            tables: indexes.tables,
            notes: indexes.notes,
        }
    }

    /// The path of the menu line a node opens or closes (a line with lines below it), if it is one.
    pub(crate) fn opener(&self, node: NodeId) -> Option<&[ElementId]> {
        self.openers.get(&node).map(Vec::as_slice)
    }

    /// The list a page key moves: the first place (in the order of the description) that scrolls.
    pub(crate) fn paging_target(&self) -> Option<&Scroll> {
        self.scrolls.values().min_by(|a, b| a.place.cmp(&b.place))
    }

    /// The place a node of a list scrolls (the list node or one of its items), if that list does not fit.
    pub(crate) fn scroll(&self, node: NodeId) -> Option<&Scroll> {
        self.scrolls.get(&node)
    }
    /// The record an item node shows (a press on it selects it), if it is an item with a record.
    pub(crate) fn item_record(&self, node: NodeId) -> Option<&Reference> {
        self.items.get(&node)
    }

    /// Whether the scene shows an item of this record: only a record that is drawn can be acted on by a line that needs a selection.
    pub(crate) fn draws(&self, record: &Reference) -> bool {
        self.items.values().any(|shown| shown == record)
    }

    /// The node a typing place is drawn as (the reverse of [`Composed::focusable`]).
    pub(crate) fn node_of_place(&self, place: &ElementId) -> Option<NodeId> {
        self.focusables
            .iter()
            .find_map(|(node, element)| (element == place).then_some(*node))
    }

    /// The typing places that carry a field, with what the record showed in each.
    pub(crate) fn inputs(&self) -> &[InputField] {
        &self.inputs
    }

    /// The place a node stands for when a press on it gives it the focus (a node of a typing block), if it is one.
    pub(crate) fn focusable(&self, node: NodeId) -> Option<&ElementId> {
        self.focusables.get(&node)
    }

    /// The place Tab (or Shift+Tab when `backwards`) moves the focus to from `current`: the next place that takes the focus in the order
    /// of the description, wrapping round; with no focus yet, the first (the last backwards). None when no place takes the focus.
    pub(crate) fn next_focus(
        &self,
        current: Option<&ElementId>,
        backwards: bool,
    ) -> Option<&ElementId> {
        let count = self.focus_order.len();
        if count == 0 {
            return None;
        }
        let at = current.and_then(|c| self.focus_order.iter().position(|e| e == c));
        let index = match (at, backwards) {
            (None, false) => 0,
            (None, true) => count - 1,
            (Some(i), false) => (i + 1) % count,
            (Some(i), true) => (i + count - 1) % count,
        };
        self.focus_order.get(index)
    }

    /// The route of a window shortcut (the key gesture of the engine, by name), whether the menu is open or not.
    pub(crate) fn shortcut(&self, key: &str) -> Option<&Route> {
        super::keys::shortcut_of_gesture(key).and_then(|shortcut| self.shortcuts.get(&shortcut))
    }

    /// Whether the node belongs to the menu (the bar or one of its entries).
    pub(crate) fn is_menu(&self, node: NodeId) -> bool {
        self.menu_nodes.contains(&node)
    }

    /// What compose left out (an entry of the menu bar with no room), next to the scene; empty when nothing was left out.
    #[must_use]
    pub fn notes(&self) -> &[ComposeNote] {
        &self.notes
    }

    /// The scene of the window.
    #[must_use]
    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// How many nodes have a route (a diagnostic; the routes themselves stay private).
    #[must_use]
    pub fn route_count(&self) -> usize {
        self.routes.len()
    }

    pub(crate) fn route(&self, node: NodeId) -> Option<&Route> {
        self.routes.get(&node)
    }
}
