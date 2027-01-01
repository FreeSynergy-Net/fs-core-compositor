//! Places to nodes: one block place is one node (with its title and text slots, and one item node per record of its source), a frame
//! place is a container node. Names are checked here: a block with the trusted prefix is refused, a block the engine cannot draw is
//! refused (`block-unsupported`). The routes of presses (an action of the description at the place, or a command binding) are collected
//! per node id, privately.
//!
//! Pattern: Builder (a walk over the description with a counter for opaque node ids).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{HashMap, HashSet};

use fs_core_engine::{
    BlockName, DisplayText, Node, NodeId, SlotName, SlotValue, TRUSTED_BLOCK_PREFIX,
};

use super::layout::Rect;
use super::live::LiveTexts;
use super::records::Record;
use super::refusal::{ComposeCode, ComposeRefusal, refuse};
use super::routes::{Route, Scroll};
use super::run::BlockSupport;
use super::settings::ComposeSettings;
use crate::description::{
    Description, ElementId, FramePlace, Name, Navigation, Place, PlaceContent, PlaceFrame, Word,
};

pub(crate) struct Build<'a> {
    pub(crate) description: &'a Description,
    pub(crate) supported: &'a BlockSupport,
    pub(crate) settings: &'a ComposeSettings,
    /// The records by source, at index source number - 1.
    pub(crate) records: &'a [Vec<Record>],
    /// The host says some data is hidden from the records (the places `partial` show).
    pub(crate) partial: bool,
    /// The label text key of each field name, by source (index source number - 1).
    pub(crate) labels: &'a [std::collections::BTreeMap<String, String>],
    /// The place being composed and the source of its block: where a missing label text is noted.
    pub(crate) current: Option<(crate::description::ElementId, Option<u32>)>,
    /// What the live views show now.
    pub(crate) views: &'a LiveTexts,
    /// The window-local state of the menu.
    pub(crate) menu: &'a super::menu::MenuState,
    pub(crate) next: u64,
    pub(crate) routes: HashMap<NodeId, Route>,
    /// The menu lines that open below themselves, by node.
    pub(crate) openers: HashMap<NodeId, Vec<crate::description::ElementId>>,
    /// The nodes of the menu (bar and entries).
    pub(crate) menu_nodes: HashSet<NodeId>,
    /// The nodes that take the focus on a press, with their place.
    pub(crate) focusables: HashMap<NodeId, crate::description::ElementId>,
    /// The typing places that carry a field: the place, the field name and the value the record showed.
    pub(crate) inputs: Vec<super::routes::InputField>,
    /// The places that take the focus, in the order of the description (the order of Tab).
    pub(crate) focus_order: Vec<crate::description::ElementId>,
    /// The record each item node shows.
    pub(crate) items: HashMap<NodeId, fs_core_value::Reference>,
    /// The nodes of a list that does not fit, with the place that scrolls.
    pub(crate) scrolls: HashMap<NodeId, Scroll>,
    /// The heads of the columns of the tables, with the place and the field a press sorts by.
    pub(crate) heads: HashMap<NodeId, super::pointer::Head>,
    /// The lines of the open head menu.
    pub(crate) head_lines: Vec<super::head_menu::HeadLine>,
    /// The dividers between panes that a pointer can move.
    pub(crate) dividers: Vec<super::pointer::Divider>,
    /// The tables the person can change the columns of.
    pub(crate) tables: HashMap<ElementId, super::columns::TableFacts>,
    /// What compose left out, for the result.
    pub(crate) notes: Vec<super::note::ComposeNote>,
    /// The outline mode is on for this window (setting on AND a person's starter).
    pub(crate) inspect: bool,
    /// The entries of the slot `parts` given so far in the scene.
    pub(crate) parts_total: usize,
}

pub(super) fn text(value: &str, what: &str) -> Result<DisplayText, ComposeRefusal> {
    DisplayText::new(value).map_err(|_| refuse(ComposeCode::TextBad, "what", what))
}

pub(super) fn slot(name: &str) -> Result<SlotName, ComposeRefusal> {
    SlotName::parse(name).map_err(|_| refuse(ComposeCode::TextBad, "what", name))
}

impl Build<'_> {
    /// The displayed label of a field of the block being composed: the text of the label key the page gave, else the field name; a key that
    /// is missing or has no text raises the note `text-missing` once for the place (never a silent fallback).
    pub(super) fn field_label(&mut self, path: &str) -> String {
        let (element, source) = self.current.clone().unzip();
        let key = source
            .flatten()
            .and_then(|number| usize::try_from(number).ok())
            .and_then(|number| number.checked_sub(1))
            .and_then(|index| self.labels.get(index))
            .and_then(|map| map.get(path));
        let shown = key
            .and_then(|key| Name::parse(key.as_str()))
            .and_then(|name| self.message(&name).map(str::to_owned));
        if let Some(text) = shown {
            return text;
        }
        if let Some(element) = element {
            let note = super::note::ComposeNote::new(super::note::NoteCode::TextMissing, element);
            if !self.notes.contains(&note) {
                self.notes.push(note);
            }
        }
        path.to_owned()
    }

    pub(super) fn id(&mut self) -> NodeId {
        self.next += 1;
        NodeId::new(self.next)
    }

    /// The displayed text of a text key: the configured language, else the first language that has the key.
    pub(crate) fn message(&self, key: &Name) -> Option<&str> {
        let all = self.description.messages.iter().filter(|m| &m.key == key);
        let mut first = None;
        for message in all {
            if message.lang == self.settings.language {
                return Some(message.text.as_str());
            }
            first.get_or_insert(message.text.as_str());
        }
        first
    }

    /// The block a node is composed with: the block itself when the engine lists it, else the named fallback of the settings when the
    /// engine lists that one; never a block the engine did not list. A block with the trusted prefix is always refused.
    pub(super) fn named(&self, block: &BlockName) -> Result<BlockName, ComposeRefusal> {
        let word = block.as_str();
        if word.starts_with(TRUSTED_BLOCK_PREFIX) {
            return Err(refuse(ComposeCode::TrustedBlockName, "block", word));
        }
        if self.supported.contains(block) {
            return Ok(block.clone());
        }
        self.settings
            .fallbacks
            .iter()
            .find(|(wanted, instead)| wanted == block && self.supported.contains(instead))
            .map(|(_, instead)| instead.clone())
            .ok_or_else(|| refuse(ComposeCode::BlockUnsupported, "block", word))
    }

    pub(super) fn container(&mut self, word: &str, area: Rect) -> Result<Node, ComposeRefusal> {
        let block =
            BlockName::parse(word).map_err(|_| refuse(ComposeCode::TextBad, "what", word))?;
        let block = self.named(&block)?;
        Ok(Node::new(self.id(), block, area.geometry()?))
    }

    /// The page: a container node of the frame word; its places stack top to bottom, except on a `list-detail` page (see `detail`).
    pub(crate) fn page(
        &mut self,
        frame: &str,
        navigation: Navigation,
        places: &[Place],
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let mut node = self.container(frame, area)?;
        // The title of the description is the title of the WINDOW (a slot of the client tree); the program identity is the frame's.
        if let Some(shown) = self.message(&self.description.title.clone()) {
            node = node.with_slot(slot("title")?, SlotValue::Text(text(shown, "title")?));
        }
        // The menu bar, when the description has a menu, takes the top strip of the page; the places share the rest. The bar is the LAST
        // child of the page: the lines below a line are drawn over the places and a press there reaches the line, not the place under it.
        let (bar, area) =
            if super::standard::expanded(&self.description.menu, self.settings.platform).is_empty()
            {
                (None, area)
            } else {
                let strip = self.settings.menu_height.min(area.height);
                let bar = self.menu_bar(Rect {
                    height: strip,
                    ..area
                })?;
                (
                    bar,
                    Rect {
                        y: area.y + i32::try_from(strip).unwrap_or(i32::MAX),
                        height: area.height - strip,
                        ..area
                    },
                )
            };
        if matches!(navigation, Navigation::ListDetail) {
            // The drawer of the frame draws the divider at the right edge of the side when it is told how wide the side is.
            let side = self.side_width(area);
            node = node.with_slot(slot("side-width")?, SlotValue::Number(i64::from(side)));
            self.list_detail(&mut node, places, area)?;
        } else {
            let shares = super::rows::stack(area, &self.fixed_heights(places));
            for (place, share) in places.iter().zip(shares) {
                node.children.push(self.place(place, share)?);
            }
        }
        node.children.extend(bar);
        Ok(node)
    }

    pub(super) fn place(&mut self, place: &Place, area: Rect) -> Result<Node, ComposeRefusal> {
        match &place.content {
            PlaceContent::Block(block) => self.block(place, block, area),
            PlaceContent::Frame(frame) => self.frame(&place.element, frame, area),
        }
    }

    fn frame(
        &mut self,
        element: &ElementId,
        frame: &FramePlace,
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let setting = |name: &str| {
            frame
                .set
                .iter()
                .find(|s| s.name.as_str() == name)
                .map(|s| s.value.as_str())
        };
        let mut node = self.container(frame.frame.word(), area)?;
        match frame.frame {
            PlaceFrame::Tabs => {
                let wanted = setting("active");
                let active = frame
                    .children
                    .iter()
                    .find(|child| Some(child.at.as_str()) == wanted)
                    .or_else(|| frame.children.first());
                node = node.with_slot(
                    slot("count")?,
                    SlotValue::Number(i64::try_from(frame.children.len()).unwrap_or(i64::MAX)),
                );
                if let Some(child) = active {
                    node.children.push(self.place(child, area)?);
                }
            }
            PlaceFrame::Flow => {
                let shares = self.flow_areas(frame, area)?;
                for (child, share) in frame.children.iter().zip(shares) {
                    node.children.push(self.place(child, share)?);
                }
            }
            PlaceFrame::Split => {
                let shares = self.split_areas(element, frame, area)?;
                for (child, share) in frame.children.iter().zip(shares) {
                    node.children.push(self.place(child, share)?);
                }
            }
        }
        Ok(node)
    }
}
