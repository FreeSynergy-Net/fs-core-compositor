//! The kinds of value a form field can hold, as data the host hands in: for each kind name (a bind says `kind = "email-address"`) the input
//! hint word, a check that also gives the text to show, an optional link and the texts of the refusals. The compositor knows no kind by
//! name and depends on no kind crate: the host fills the table from the kinds it has.
//!
//! Pattern: Registry (data) of plain functions, read at compose.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use super::ComposeSettings;
use crate::description::Name;

/// What a kind makes of a typed text: the text to show, or the word of the problem.
pub type KindCheck = fn(&str) -> Result<String, String>;

/// The link a valid text of the kind gives (`mailto:...`, `tel:...`), when the kind has one. A link function builds ONLY fixed-scheme links
/// (the scheme is part of the kind, never taken from the text), and the engine opens only the schemes on its own allow list.
pub type KindLink = fn(&str) -> Option<String>;

/// One kind of value.
#[derive(Clone, Debug)]
pub struct FieldKind {
    /// The input hint word of the engine (the HTML input modes: `email`, `tel`).
    pub input_hint: String,
    /// The check of the kind: the one check, the form has no second validator.
    pub check: KindCheck,
    /// The link of a valid text, when the kind has one.
    pub link: Option<KindLink>,
}

impl PartialEq for FieldKind {
    fn eq(&self, other: &Self) -> bool {
        self.input_hint == other.input_hint
            && self.link.is_some() == other.link.is_some()
            && std::ptr::fn_addr_eq(self.check, other.check)
    }
}

impl Eq for FieldKind {}

/// The kinds a host knows, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldKinds {
    kinds: BTreeMap<Name, FieldKind>,
}

impl FieldKinds {
    /// No kind: every field is plain text.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The table with one more kind.
    #[must_use]
    pub fn with(mut self, name: Name, kind: FieldKind) -> Self {
        self.kinds.insert(name, kind);
        self
    }

    /// The kind of this name, if the host has it.
    #[must_use]
    pub fn get(&self, name: &Name) -> Option<&FieldKind> {
        self.kinds.get(name)
    }
}

impl ComposeSettings {
    /// The kinds of value the host knows (what a field of a kind checks, hints and links).
    #[must_use]
    pub fn with_field_kinds(mut self, kinds: FieldKinds) -> Self {
        self.field_kinds = kinds;
        self
    }
}
