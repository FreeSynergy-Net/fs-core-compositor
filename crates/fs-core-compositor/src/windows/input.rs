//! Input into a window: the compositor routes a raw input against the scene of the window (`route_input`), turns a press on a node with a
//! command into an [`ActionRequest`](super::action::ActionRequest) (through the private routes) and hands it to the sink; an input of the trusted layer is the
//! compositor's own. Input is per window: a window of another subject is `window-unknown`, so a press can never reach the node of
//! another window.
//!
//! The decision itself (what a press, a key or a wheel step comes to) is in `decide`.
//!
//! Pattern: Command hand-off (the compositor decides nothing about the action; the workflow host does).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineCode, EngineRefusal, WindowRef, refuse};
use fs_core_engine::{Gesture, RawInput, Routed, SceneEvent, route_input};

use super::action::ActionSink;
use super::action::{ActionAnswer, CompositorEvent, InputOutcome};
use super::actor::{Actor, ActorKind};
use super::compositor::{Ports, StampedView};
use super::decide::{Edit, Local, Next, block_of, key_next, pointer_next, press_next, type_next};
use super::ports::Clock;
use super::present::Commit;
use super::scroll::scroll_next;

use fs_core_compositor_contract::Engine;

use crate::compose::{gesture_name, typing_takes};

impl<P: Ports> StampedView<P> {
    /// A word of an AI actor on a window that does not carry the AI mark yet draws the window again WITH the mark, before anything else
    /// happens (so an action of the AI never comes from an unmarked window). The mark stays until the window closes.
    fn mark_for_ai(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
    ) -> Result<(), EngineRefusal> {
        let shared = &self.compositor.shared;
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            table.touch(subject, shared.clock.now(), &shared.limits);
            let owned = table.own(subject, window)?;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        if actor.kind() != ActorKind::Ai || marked {
            return Ok(());
        }
        let (drawn, _) = self.present(window, &state, actor, surface, true)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// One raw input into `window`.
    ///
    /// A press on a line that has lines below it opens or closes them; a press on a command line hands off its command and closes the
    /// menu; a press elsewhere, Escape and the loss of the focus close an open menu (the press is consumed). A press on a line of a closed
    /// submenu cannot happen: that line has no node.
    ///
    /// # Errors
    /// `delegation-required` for the plain stamp, `window-unknown` for a window that is not this subject's, and what the sink refuses.
    pub fn input(&self, window: WindowRef, raw: RawInput) -> Result<InputOutcome, EngineRefusal> {
        let (subject, actor) = self.parts()?;
        let shared = &self.compositor.shared;
        self.mark_for_ai(&subject, &actor, window)?;
        let at = raw.position;
        let next = {
            let mut table = self.compositor.lock();
            table.touch(&subject, shared.clock.now(), &shared.limits);
            let owned = table.own(&subject, window)?;
            let menu_open = !owned.menu.open.is_empty();
            let open_now = owned.menu.open.clone();
            let focus_now = owned.menu.focus.clone();
            let selection_now = owned.menu.selection.clone();
            let typed_now = owned.menu.typed.clone();
            let scroll_now = owned.menu.scroll.clone();
            let scroll_x_now = owned.menu.scroll_x.clone();
            let sort_now = owned.menu.sort.clone();
            let drag_now = owned.menu.drag;
            let head_now = owned.menu.head.clone();
            let head_menu_now = owned.menu.head_menu.is_some();
            let drawn = owned
                .drawn
                .as_ref()
                .ok_or_else(|| refuse(EngineCode::WindowUnknown))?;
            let press = matches!(raw.gesture, Gesture::Press(_));
            let gesture_key = match &raw.gesture {
                // the automatic repeats of a held key are no shortcut: a destroying shortcut fires on the first press only
                Gesture::Key { key, repeat: false } => gesture_name(key.as_str()),
                _ => None,
            };
            let local = Local {
                open: &open_now,
                focus: focus_now.as_ref(),
                typed: &typed_now,
                selection: selection_now.as_ref(),
                sort: &sort_now,
                drag: drag_now,
                head: head_now.as_ref(),
                head_menu: head_menu_now,
                person: actor.kind() == super::actor::ActorKind::Starter,
                window,
            };
            let pointer = pointer_next(&drawn.composed, &raw.gesture, &local);
            let closes = matches!(&raw.gesture, Gesture::FocusOut)
                || matches!(&raw.gesture, Gesture::Key { key, .. } if key.as_str() == "escape");
            if head_menu_now && closes {
                Next::HeadMenu(None)
            } else if menu_open && closes {
                Next::Open(Vec::new())
            } else {
                match route_input(drawn.composed.scene(), raw) {
                    Routed::Trusted(event) => {
                        return Ok(InputOutcome::Trusted(CompositorEvent::Trusted {
                            window,
                            event,
                        }));
                    }
                    Routed::Client(_) | Routed::Dropped if pointer.is_some() => {
                        pointer.unwrap_or(Next::Nothing)
                    }
                    Routed::Client(event) if press => {
                        press_next(&drawn.composed, event.node, &local)
                    }
                    // A key goes to the focused node first; a focused typing node takes the keys it types with, every other key (and a
                    // key with no focused node at all) is a window shortcut when a menu line has it.
                    Routed::Client(SceneEvent {
                        node,
                        gesture: Gesture::Key { key, repeat },
                    }) => {
                        let key = gesture_name(key.as_str()).unwrap_or_default();
                        let typing = block_of(drawn.composed.scene(), node)
                            .is_some_and(|block| shared.settings.typing_blocks.contains(&block));
                        if typing && key == "backspace" {
                            type_next(&drawn.composed, node, Edit::Backspace)
                        } else if (typing && typing_takes(&key, shared.settings.platform)) || repeat
                        {
                            Next::Nothing
                        } else {
                            key_next(&drawn.composed, &key, &local)
                        }
                    }
                    Routed::Dropped => gesture_key
                        .map_or(Next::Nothing, |key| key_next(&drawn.composed, &key, &local)),
                    Routed::Client(SceneEvent {
                        node,
                        gesture:
                            Gesture::Scroll {
                                horizontal,
                                vertical,
                            },
                    }) => scroll_next(
                        &drawn.composed,
                        node,
                        (horizontal, vertical),
                        &scroll_now,
                        &scroll_x_now,
                    ),
                    Routed::Client(SceneEvent {
                        node,
                        gesture: Gesture::TextInput(typed),
                    }) => type_next(
                        &drawn.composed,
                        node,
                        Edit::Append(typed.as_str().to_owned()),
                    ),
                    Routed::Client(_) => Next::Nothing,
                }
            }
        };
        let outcome = self.finish(&subject, &actor, window, next)?;
        self.point_cursor(&subject, window, at);
        Ok(outcome)
    }

    /// Does what one input came to, after the lock is released: a menu, focus, scroll or selection change draws the window again; a
    /// hand-off goes to the sink, whose answer alone closes the window.
    fn finish(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        next: Next,
    ) -> Result<InputOutcome, EngineRefusal> {
        let shared = &self.compositor.shared;
        match next {
            Next::Nothing => Ok(InputOutcome::Ignored),
            Next::Open(open) => {
                self.set_menu(subject, actor, window, open)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Type(place, edit) => {
                self.set_typed(subject, actor, window, place, &edit)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Focus(place) => {
                self.set_focus(subject, actor, window, place)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Scroll(place, first) => {
                self.set_scroll(subject, actor, window, place, first)?;
                Ok(InputOutcome::Ignored)
            }
            Next::HeadMenu(menu) => {
                self.set_head_menu(subject, actor, window, menu)?;
                Ok(InputOutcome::Ignored)
            }
            Next::HeadLine(step, stays_open) => {
                let told = self.set_head(subject, actor, window, *step)?;
                if !stays_open {
                    self.set_head_menu(subject, actor, window, None)?;
                }
                Ok(told.map_or(InputOutcome::Ignored, |(key, text)| {
                    InputOutcome::GridLayoutChanged { key, text }
                }))
            }
            Next::Copy(place, row, field, scope) => {
                let refused =
                    self.copy_cells(subject, actor, window, (&place, &row, &field, scope))?;
                self.set_head_menu(subject, actor, window, None)?;
                Ok(
                    refused.map_or(InputOutcome::Ignored, |reason| InputOutcome::CopyRefused {
                        reason,
                    }),
                )
            }
            Next::FitAll(place) => {
                let told = self.fit_all_columns(subject, actor, window, &place)?;
                self.set_head_menu(subject, actor, window, None)?;
                Ok(told.map_or(InputOutcome::Ignored, |(key, text)| {
                    InputOutcome::GridLayoutChanged { key, text }
                }))
            }
            Next::Fit(ask) => Ok(self
                .fit_column(subject, actor, window, &ask)?
                .map_or(InputOutcome::Ignored, |(key, text)| {
                    InputOutcome::GridLayoutChanged { key, text }
                })),
            Next::ScrollX(place, pixels) => {
                self.set_scroll_x(subject, actor, window, place, pixels)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Head(step) => Ok(self
                .set_head(subject, actor, window, *step)?
                .map_or(InputOutcome::Ignored, |(key, text)| {
                    InputOutcome::GridLayoutChanged { key, text }
                })),
            Next::Resize(resized, drag) => {
                self.set_resize(subject, actor, window, resized, drag)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Sort(place, choice) => {
                self.set_sort(subject, actor, window, place, choice)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Deselect => {
                self.set_selection(subject, actor, window, None)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Select(record) => {
                self.set_selection(subject, actor, window, Some(record))?;
                Ok(InputOutcome::Ignored)
            }
            Next::Hand(request, close_menu, select) => {
                let request = *request;
                // the window closes only when the sink's answer says so
                if shared.sink.hand_off(&subject.0, actor, request.clone())?
                    == ActionAnswer::CloseWindow
                {
                    self.close(window)?;
                    return Ok(InputOutcome::HandedOff(request));
                }
                if close_menu {
                    self.set_menu(subject, actor, window, Vec::new())?;
                }
                if let Some(record) = select {
                    self.set_selection(subject, actor, window, Some(record))?;
                }
                Ok(InputOutcome::HandedOff(request))
            }
        }
    }
}
