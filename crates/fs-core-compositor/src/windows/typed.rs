//! The text typed into a typing place: one setter of the window table. Typed text is appended, a backspace deletes the last character;
//! the text of a place never grows past `TYPED_MAX` characters. The window is drawn again with the text as the `value` of the node.
//!
//! Pattern: State setter of the window table.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_characters::is_format_character;
use fs_core_compositor_contract::{EngineRefusal, WindowRef};
use fs_core_engine::{Edited, Selected};

use super::action::InputOutcome;
use super::actor::Actor;
use super::compositor::{Ports, StampedView};
use super::connection::Drawer;
use super::decide::{Edit, Next};
use super::present::Commit;
use crate::compose::{PlaceEdit, TYPED_MAX};
use crate::description::ElementId;

impl<P: Ports> StampedView<P> {
    /// Applies `edit` to the typed text of `place` and draws the window again; nothing happens when the text stays the same.
    pub(super) fn set_typed(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        place: ElementId,
        edit: &Edit,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            // typing goes on from what the place shows: what was typed, else what the record showed
            let before = owned.menu.typed.get(&place).cloned().or_else(|| {
                owned.drawn.as_ref().and_then(|drawn| {
                    drawn
                        .composed
                        .inputs()
                        .iter()
                        .find(|input| input.place == place)
                        .and_then(|input| input.shown.clone())
                })
            });
            let mut text = before.clone().unwrap_or_default();
            match edit {
                Edit::Append(more) => {
                    let room = TYPED_MAX.saturating_sub(text.chars().count());
                    text.extend(
                        more.chars()
                            .filter(|c| !c.is_control() && !is_format_character(*c))
                            .take(room),
                    );
                }
                Edit::Backspace => {
                    text.pop();
                }
            }
            if before.as_deref() == Some(text.as_str()) {
                return Ok(());
            }
            // the fallback typing (an engine that does not edit) rules the text: the live editing of the place starts again from it
            owned.menu.edits.remove(&place);
            owned.menu.typed.insert(place, text);
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }
}

/// Does the text keep the rules of a typing place: no control or format character, at most `TYPED_MAX` characters.
fn fits_rules(text: &str) -> bool {
    text.chars().count() <= TYPED_MAX
        && !text
            .chars()
            .any(|c| c.is_control() || is_format_character(c))
}

/// The most bytes one typing place holds (a character is at most four bytes).
const EDIT_MAX_BYTES: usize = TYPED_MAX * 4;

impl<P: Ports> StampedView<P> {
    /// The engine reports a change of the text of `place`: the host text takes it when it is based on the revision and the step the host
    /// expects, and the window is drawn again with the new text. A change the host refuses leaves the text as it was, and the engine is given
    /// the text again with a new revision, so that both agree.
    pub(super) fn set_edited(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        place: ElementId,
        edited: &Edited,
    ) -> Result<(), EngineRefusal> {
        let resync = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            let shown = owned.menu.typed.get(&place).cloned().or_else(|| {
                owned.drawn.as_ref().and_then(|drawn| {
                    drawn
                        .composed
                        .inputs()
                        .iter()
                        .find(|input| input.place == place)
                        .and_then(|input| input.shown.clone())
                })
            });
            let target = owned.drawn.as_ref().map(|d| d.target);
            let node = owned
                .drawn
                .as_ref()
                .and_then(|drawn| drawn.composed.node_of_place(&place));
            let edit = owned
                .menu
                .edits
                .entry(place.clone())
                .or_insert_with(|| PlaceEdit::new(&shown.unwrap_or_default(), EDIT_MAX_BYTES));
            // the engine's text is taken under the rules of the fallback typing too: no control or format character, at most TYPED_MAX characters
            let before = edit.clone();
            if edit.apply(edited).is_ok() && fits_rules(edit.text()) {
                let text = edit.text().to_owned();
                owned.menu.typed.insert(place, text);
                None
            } else {
                // the refused change leaves the text as it was; a new revision is made ONLY when the engine can be told (else the next change would be stale)
                *edit = before;
                let (text, cursor) = (edit.text().to_owned(), edit.cursor());
                let cursor = cursor.min(text.len());
                target.zip(node).and_then(|at| {
                    edit.replace(&text, Some(cursor))
                        .ok()
                        .map(|set| (set, at))
                })
            }
        };
        if let Some((set, (target, node))) = resync {
            self.compositor.shared.draw.set_text(target, node, set);
            return Ok(());
        }
        self.redraw_window(subject, actor, window)
    }

    /// The engine reports a moved cursor or selection of `place`; a report that does not fit the text is dropped.
    pub(super) fn set_selected(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        window: WindowRef,
        place: &ElementId,
        selected: &Selected,
    ) -> Result<(), EngineRefusal> {
        let mut table = self.compositor.lock();
        let owned = table.own(subject, window)?;
        if let Some(edit) = owned.menu.edits.get_mut(place) {
            // a report about another revision or outside the text is stale: the engine is told the text again by the next change
            edit.select(selected).ok();
        }
        Ok(())
    }

    /// The window is drawn again with its window-local state (the typed text changed).
    fn redraw_window(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// Does what the typing of a window came to: the text of a place changes (fallback typing), the engine reports a change or a moved cursor.
    pub(super) fn finish_typing(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        next: Next,
    ) -> Result<InputOutcome, EngineRefusal> {
        match next {
            Next::Type(place, edit) => self.set_typed(subject, actor, window, place, &edit)?,
            Next::Edited(place, edited) => {
                self.set_edited(subject, actor, window, place, &edited)?;
            }
            Next::Selected(place, selected) => {
                self.set_selected(subject, window, &place, &selected)?;
            }
            _ => {}
        }
        Ok(InputOutcome::Ignored)
    }
}
