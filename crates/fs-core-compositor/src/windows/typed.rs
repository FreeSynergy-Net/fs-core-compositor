//! The text typed into a typing place: one setter of the window table. Typed text is appended, a backspace deletes the last character;
//! the text of a place never grows past `TYPED_MAX` characters. The window is drawn again with the text as the `value` of the node.
//!
//! Pattern: State setter of the window table.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_characters::is_format_character;
use fs_core_compositor_contract::{EngineRefusal, WindowRef};

use super::actor::Actor;
use super::compositor::{Ports, StampedView};
use super::decide::Edit;
use super::present::Commit;
use crate::compose::TYPED_MAX;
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
