//! The typed model of a frontend description: what the compositor reads about one frontend. Plain data; the one reader is
//! `read_description`. Every node carries its `ElementId`.
//!
//! Pattern: Composite (a page holds places, a frame place holds places) of Value objects; behaviour lives outside.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{BlockName, SlotName};

use super::names::{CommandName, ElementId, FieldName, Name, ScopeToken, Text};
use super::sample::Sample;
use super::words::{
    BindRole, MenuCondition, MenuKind, Navigation, OrderBy, PageFrame, PlaceFrame, Trigger,
};

/// The schema (format) number of a description.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Schema {
    /// Format 3.
    V3,
    /// Format 4.
    V4,
}

impl Schema {
    /// The oldest number the reader accepts.
    pub const OLDEST: u32 = 3;
    /// The newest number the reader accepts.
    pub const NEWEST: u32 = 4;
}

/// A whole description of a frontend.
#[derive(Clone, Debug, PartialEq)]
pub struct Description {
    /// The schema number.
    pub schema: Schema,
    /// The name of the frontend.
    pub id: Name,
    /// The program kind it extends (`net.freesynergy.Capture`).
    pub extends: Text,
    /// The host binary that runs it. MIGRATION FACET of schema 3 only: `Some` for schema 3 (required there), always `None` for schema 4
    /// (which has no runner key). Deleted when the count of schema 3 files is 0 (`CHECKLIST.md`).
    pub exec: Option<Name>,
    /// The text key of the title.
    pub title: Name,
    /// The named style, if any.
    pub style: Option<Name>,
    /// The contracts the description needs.
    pub requires: Vec<Requires>,
    /// The data sources, numbered by position from 1.
    pub sources: Vec<Source>,
    /// The menu tree.
    pub menu: Vec<MenuLine>,
    /// The pages.
    pub pages: Vec<Page>,
    /// The actions.
    pub actions: Vec<Action>,
    /// The views.
    pub views: Vec<View>,
    /// The texts by key and language.
    pub messages: Vec<Message>,
    /// The `[sample]` section, opaque.
    pub sample: Option<Sample>,
}

/// A required contract range, such as `capture@>=0.0.1, <0.2.0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requires {
    /// The node id.
    pub element: ElementId,
    /// The range text.
    pub contract: Text,
}

/// A data source; its number is its position starting at 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// The node id.
    pub element: ElementId,
    /// The number (`source = N` elsewhere).
    pub number: u32,
    /// The contract range.
    pub contract: Text,
    /// The name of the data type.
    pub data_type: Text,
    /// Which records.
    pub scope: ScopeToken,
}

/// One menu line; `children` make the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuLine {
    /// The node id.
    pub element: ElementId,
    /// The kind of line.
    pub kind: MenuKind,
    /// The text key of the label.
    pub label: Option<Name>,
    /// The command and the number of the source it belongs to.
    pub command: Option<(u32, CommandName)>,
    /// When the line applies.
    pub on: Option<MenuCondition>,
    /// Whether the reader is asked first (the word `confirm` on the line); a command that an action of the description declares with
    /// `confirm` asks first from the menu too.
    pub confirm: bool,
    /// The keyboard shortcut.
    pub shortcut: Option<Text>,
    /// The name of the view a view line opens.
    pub view: Option<Name>,
    /// The lines below.
    pub children: Vec<MenuLine>,
    /// Whether the line came from the expansion of a standard line (`standard-program`). The reader never sets it: a line a description
    /// writes itself is never a standard line, whatever command word it names.
    pub standard: bool,
}

/// A page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The node id.
    pub element: ElementId,
    /// The page name.
    pub name: Name,
    /// The frame of the window.
    pub frame: PageFrame,
    /// How the page moves between places.
    pub navigation: Navigation,
    /// The places, in file order.
    pub places: Vec<Place>,
}

/// A place of a page: a block or a frame with places of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The node id.
    pub element: ElementId,
    /// The name of the place (`at`).
    pub at: Name,
    /// What the place holds.
    pub content: PlaceContent,
}

/// What a place holds.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaceContent {
    /// A block (a leaf).
    Block(BlockPlace),
    /// A frame with children.
    Frame(FramePlace),
}

/// A block at a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockPlace {
    /// The block name, checked against the supplied known names.
    pub block: BlockName,
    /// The number of the source the block shows.
    pub source: Option<u32>,
    /// The text key of the title.
    pub title: Option<Name>,
    /// The text key of the text.
    pub text: Option<Name>,
    /// The settings (`set`), in byte order of the name.
    pub set: Vec<Setting>,
    /// The bindings of the block's slots.
    pub binds: Vec<Bind>,
}

/// A frame at a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FramePlace {
    /// The kind of frame.
    pub frame: PlaceFrame,
    /// The settings (`set`), in byte order of the name.
    pub set: Vec<Setting>,
    /// The places inside.
    pub children: Vec<Place>,
}

/// One setting: a name and a text value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    /// The name.
    pub name: Name,
    /// The value.
    pub value: Text,
}

/// The binding of one slot of a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bind {
    /// The node id.
    pub element: ElementId,
    /// The slot name.
    pub slot: SlotName,
    /// The position among bindings of the same slot.
    pub nth: u32,
    /// What the slot binds to.
    pub from: BindFrom,
    /// The number of the source (only for a grouping): the heads of the groups come from there.
    pub source: Option<u32>,
    /// The kind of value the field holds (`email-address`, `phone-number`): the host's table of field kinds says what a field of it checks,
    /// hints and links; the compositor knows no kind by name.
    pub kind: Option<Name>,
    /// The field is a secret by the description (`secret = true`): what is typed into it is never drawn, even when no record shows it masked
    /// (a new record, an empty password field).
    pub secret: bool,
}

/// What a slot binds to.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindFrom {
    /// The records of the source of the block (no selector).
    Records,
    /// A field of the record and how it is shown.
    Field {
        /// The field name.
        path: FieldName,
        /// How it is shown.
        role: BindRole,
    },
    /// A grouping.
    Grouping(Name),
    /// A named order.
    Order(Name),
    /// A command.
    Command(CommandName),
    /// The lock of the record.
    Lock,
    /// A live view: the text the view shows now fills the slot (the name is data of the description; the compositor knows no view).
    View(Name),
}

/// An action of a trigger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    /// The node id.
    pub element: ElementId,
    /// The place whose slot it binds; `None`: a trigger of the page.
    pub at: Option<ElementId>,
    /// What triggers it.
    pub trigger: Trigger,
    /// The number of the source of the command.
    pub source: u32,
    /// The command.
    pub command: CommandName,
    /// Whether the reader is asked first.
    pub confirm: bool,
    /// The condition under which the action is valid (`selected`: only while a record is selected, and the request then carries it).
    pub on: Option<MenuCondition>,
}

/// A view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The node id.
    pub element: ElementId,
    /// The view name.
    pub name: Name,
    /// The block this view draws, if not the block of the place.
    pub block: Option<BlockName>,
    /// The grouping name.
    pub grouping: Option<Name>,
    /// The orders.
    pub orders: Vec<ViewOrder>,
}

/// One order of a view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewOrder {
    /// The node id.
    pub element: ElementId,
    /// By field or by named order.
    pub by: OrderBy,
    /// The field or order name.
    pub name: Name,
    /// Descending.
    pub descending: bool,
}

/// A text in one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// The node id.
    pub element: ElementId,
    /// The text key.
    pub key: Name,
    /// The language (`en`, `de`).
    pub lang: Name,
    /// The text.
    pub text: Text,
}
