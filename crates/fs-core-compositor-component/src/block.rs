//! One block: what it takes and what it shows.
//!
//! Pattern: Value Object (read from the contract file, never built by a drawer).

use serde::Deserialize;

/// What a slot takes. A closed set: a contract file with another word is refused when it is read, and a new kind breaks every
/// consumer at compile time (the enum is not `non_exhaustive` on purpose).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SlotKind {
    /// Records (rows, cards).
    Records,
    /// One displayed value.
    Value,
    /// A command the page may call.
    Command,
    /// A grouping of the records (columns, lanes).
    Grouping,
}

/// One slot of a block: a named place a value, records or a command are bound to.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Slot {
    /// The slot name.
    pub slot: String,
    /// What it takes.
    pub kind: SlotKind,
    /// How many bindings it takes at most (commands), when said.
    #[serde(default)]
    pub repeat: Option<u32>,
    /// The block cannot be drawn without it.
    #[serde(default)]
    pub required: bool,
}

/// One part of a block as the outline mode shows it (the block's own declaration: a program repo never lists parts). The rectangle is in
/// thousandths of the node box, `at = [x, y, width, height]`, the origin is the top-left corner of the node. For a block whose inside the
/// engine's painter lays out (such as `form-field`) the rectangle is only an approximation until the painter's own areas become the truth.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PartOutline {
    /// The name of the part (one of the block's `parts`).
    pub name: String,
    /// The rectangle in thousandths of the node box: x, y, width, height.
    pub at: [u32; 4],
    /// The key of the text object that says what the part does; the compositor resolves it from the shared texts, so no value of any
    /// field can enter it.
    pub effect: String,
}

/// One block of the contract.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Block {
    /// A line saying what the block is.
    #[serde(default)]
    pub summary: String,
    /// The slots it takes.
    #[serde(default)]
    pub accepts: Vec<Slot>,
    /// The parts a drawer must name.
    #[serde(default)]
    pub parts: Vec<String>,
    /// The states it shows.
    #[serde(default)]
    pub states: Vec<String>,
    /// The variants it knows.
    #[serde(default)]
    pub variants: Vec<String>,
    /// What it tells the page on its own (`choice`).
    #[serde(default)]
    pub reports: Vec<String>,
    /// The outlines of its parts for the outline mode (`[[block.<name>.part]]`); none when the block declares none.
    #[serde(default, rename = "part")]
    pub outlines: Vec<PartOutline>,
}

impl Block {
    /// The slot named `name`.
    pub fn slot(&self, name: &str) -> Option<&Slot> {
        self.accepts.iter().find(|s| s.slot == name)
    }

    /// The slots a binding must not leave out.
    pub fn required(&self) -> impl Iterator<Item = &Slot> {
        self.accepts.iter().filter(|s| s.required)
    }

    /// Does the block show this state?
    pub fn has_state(&self, state: &str) -> bool {
        self.states.iter().any(|s| s == state)
    }

    /// Does the block name this part?
    pub fn has_part(&self, part: &str) -> bool {
        self.parts.iter().any(|p| p == part)
    }
}
