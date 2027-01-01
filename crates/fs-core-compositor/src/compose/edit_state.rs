//! The live editing state of one typing place, as the engine 0.3.0 contract has it: the host keeps the TRUTH of the text (`HostText`: the
//! text, its revision and the next step), the engine reports every change against a revision, and the cursor and the selection are kept
//! next to it. A change is taken only when it is based on the revision and the step the host expects; a refused change leaves the text as it
//! was, and the window sets the text again (a new revision) so the engine and the host agree.
//!
//! Pattern: Value object over the engine's host-side text (checked methods only).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{ByteRange, EditRefusal, Edited, HostText, Revision, Selected, SetText};

/// The editing state of one typing place of a window.
#[derive(Clone, Debug)]
pub struct PlaceEdit {
    host: HostText,
    cursor: usize,
    selection: Option<ByteRange>,
}

impl PartialEq for PlaceEdit {
    fn eq(&self, other: &Self) -> bool {
        self.host.text() == other.host.text()
            && self.host.revision() == other.host.revision()
            && self.cursor == other.cursor
            && self.selection == other.selection
    }
}

impl Eq for PlaceEdit {}

impl PlaceEdit {
    /// The editing of `text` at the first revision, the cursor at its end, with the limit `max_bytes`.
    #[must_use]
    pub fn new(text: &str, max_bytes: usize) -> Self {
        Self {
            host: HostText::new(text, max_bytes),
            cursor: text.len(),
            selection: None,
        }
    }

    /// The text.
    #[must_use]
    pub fn text(&self) -> &str {
        self.host.text()
    }

    /// The revision of the text.
    #[must_use]
    pub fn revision(&self) -> Revision {
        self.host.revision()
    }

    /// The cursor (a byte offset).
    #[must_use]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// The selection, when there is one.
    #[must_use]
    pub fn selection(&self) -> Option<ByteRange> {
        self.selection
    }

    /// Takes a change of the engine: the text, the cursor and the selection become what the change says.
    ///
    /// # Errors
    /// The refusal of the host text (stale revision or step, a range or offset that does not fit); nothing changes then.
    pub fn apply(&mut self, edited: &Edited) -> Result<(), EditRefusal> {
        self.host.apply(edited)?;
        self.cursor = edited.cursor;
        self.selection = edited.selection;
        Ok(())
    }

    /// Takes a moved cursor or selection of the engine (no change of the text).
    ///
    /// # Errors
    /// The refusal of the check (another revision, an offset outside the text or inside a character); nothing changes then.
    pub fn select(&mut self, selected: &Selected) -> Result<(), EditRefusal> {
        self.host.check_selected(selected)?;
        self.cursor = selected.cursor;
        self.selection = selected.selection;
        Ok(())
    }

    /// Sets a text of the host (a load, a fallback typing, a resync after a refusal): a new revision, the cursor at `cursor` (else the end),
    /// no selection. Answers the order for the engine.
    ///
    /// # Errors
    /// `TooLarge` or an offset that does not fit; nothing changes then.
    pub fn replace(&mut self, text: &str, cursor: Option<usize>) -> Result<SetText, EditRefusal> {
        let at = cursor.unwrap_or(text.len());
        let set = self.host.replace(text, Some(at))?;
        self.cursor = at;
        self.selection = None;
        Ok(set)
    }
}
