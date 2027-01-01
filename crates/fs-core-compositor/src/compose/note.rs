//! The notes of a compose: facts the compose result carries next to the scene when it had to leave something out, never a refusal and
//! never a log line. The host may show them or ignore them; the scene is complete in the sense that it can be drawn.
//!
//! Pattern: Value object (a closed code plus the element it names and, where it applies, the setting).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::description::ElementId;

/// What a note says.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteCode {
    /// A top-level menu entry had no room left in the menu bar and is not drawn.
    MenuBarOverflow,
    /// A place of a `list-detail` page other than `side` and `main` (for example `empty`, `partial`) is not composed: its show
    /// condition is a later card.
    PlaceNotShown,
    /// A part of a `flow` frame stated a size the contract does not allow, or a lower bound above its upper bound; the setting was
    /// clamped (`ComposeNote::setting` names it).
    SizeClamped,
    /// The label text of a field is missing or has no text in any language: the field name is shown instead (the page said which key it
    /// is, or the host named no key at all). Not stopping: the scene can be drawn.
    TextMissing,
    /// The layout text a person set for a grid cannot be read: the grid keeps the layout of its program.
    LayoutUnreadable,
    /// The outline mode (`inspect-parts`) cut parts at the bound of the engine (64 per node, 1024 per scene): the scene can be drawn, some
    /// parts are not shown.
    PartsCut,
}

impl NoteCode {
    /// The stable word of the code.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MenuBarOverflow => "menu-bar-overflow",
            Self::PlaceNotShown => "place-not-shown",
            Self::SizeClamped => "size-clamped",
            Self::TextMissing => "text-missing",
            Self::LayoutUnreadable => "layout-unreadable",
            Self::PartsCut => "parts-cut",
        }
    }
}

/// One note: the code and the element of the description it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposeNote {
    code: NoteCode,
    element: ElementId,
    setting: Option<&'static str>,
}

impl ComposeNote {
    /// A note of `code` about `element`.
    #[must_use]
    pub fn new(code: NoteCode, element: ElementId) -> Self {
        Self {
            code,
            element,
            setting: None,
        }
    }

    /// The same note naming the setting it is about (for example `max-width`).
    #[must_use]
    pub fn with_setting(mut self, setting: &'static str) -> Self {
        self.setting = Some(setting);
        self
    }

    /// The setting the note is about, if it names one.
    #[must_use]
    pub fn setting(&self) -> Option<&'static str> {
        self.setting
    }

    /// What the note says.
    #[must_use]
    pub fn code(&self) -> NoteCode {
        self.code
    }

    /// The element it names.
    #[must_use]
    pub fn element(&self) -> &ElementId {
        &self.element
    }
}
