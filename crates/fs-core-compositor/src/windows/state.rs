//! The window-local state a window keeps and draws again for: the open lines of the menu, the selection, the scroll of a list, the sort of a table,
//! the moved dividers and the focus. Each setter changes the state under the lock of the table and draws the window again outside it; nothing
//! happens when the state is the same.
//!
//! Pattern: State setters of the window table (one small method per fact).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineRefusal, WindowRef};
use fs_core_value::Reference;
use fs_object_grid_layout::GridKey;

use super::actor::Actor;
use super::compositor::{Ports, StampedView};
use super::head::{HeadStep, head_picture};
use super::present::Commit;
use crate::compose::{HeadGesture, Resized, SortChoice};
use crate::description::ElementId;

impl<P: Ports> StampedView<P> {
    /// The open lines of the menu of `window` become `open` (window-local state), and the window is drawn again; nothing happens when the
    /// state is the same.
    pub(super) fn set_menu(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        open: Vec<ElementId>,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.open == open {
                return Ok(());
            }
            owned.menu.open = open;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// The place that has the focus in `window` becomes `focus`, and the window is drawn again; nothing happens when it is the same.
    /// The record that is selected in `window` becomes `selection`, and the window is drawn again (the item carries the state `Selected`,
    /// the lines that need a selection are enabled); nothing happens when it is the same.
    pub(super) fn set_selection(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        selection: Option<Reference>,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.selection == selection {
                return Ok(());
            }
            owned.menu.selected = selection.is_some();
            owned.menu.selection = selection;
            owned.menu.typed.clear();
            owned.menu.edits.clear();
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// The table at `place` is scrolled `pixels` to the left, and the window is drawn again; nothing happens when it is the same.
    pub(super) fn set_scroll_x(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        place: ElementId,
        pixels: u32,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.scroll_x.get(&place).copied().unwrap_or(0) == pixels {
                return Ok(());
            }
            owned.menu.scroll_x.insert(place, pixels);
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// The list at `place` shows from the item `first`, and the window is drawn again; nothing happens when it is the same.
    pub(super) fn set_scroll(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        place: ElementId,
        first: usize,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.scroll.get(&place).copied().unwrap_or(0) == first {
                return Ok(());
            }
            owned.menu.scroll.insert(place, first);
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// The table at `place` is sorted by `choice`, and the window is drawn again; nothing happens when it is the same.
    pub(super) fn set_sort(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        place: ElementId,
        choice: SortChoice,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.sort.get(&place) == Some(&choice) {
                return Ok(());
            }
            owned.menu.sort.insert(place, choice);
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// A divider was moved: the lengths of the parts of the frame, or the width of the side, become what the pointer made of them, and the
    /// window is drawn again; the divider the pointer holds is kept (or let go) either way.
    pub(super) fn set_resize(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        resized: Option<Resized>,
        drag: Option<usize>,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            let before = (owned.menu.split.clone(), owned.menu.side);
            owned.menu.drag = drag;
            match resized {
                Some(Resized::Split(place, lengths)) => {
                    owned.menu.split.insert(place, lengths);
                }
                Some(Resized::Side(width)) => owned.menu.side = Some(width),
                None => {}
            }
            if before == (owned.menu.split.clone(), owned.menu.side) {
                return Ok(());
            }
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    pub(super) fn set_focus(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        focus: Option<ElementId>,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.focus == focus {
                return Ok(());
            }
            owned.menu.focus = focus;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// One step of the pointer on a column head: what it holds now, the layout it made (the window is drawn with it, and the host is told on the
    /// release) and the sort a click made. Returns the key and the text of the layout when the host is to be told.
    pub(super) fn set_head(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        step: HeadStep,
    ) -> Result<Option<(GridKey, String)>, EngineRefusal> {
        let (state, surface, marked, told) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            let before = head_picture(&owned.menu);
            if let Some(HeadGesture::Resize { place, .. }) = &step.gesture
                && owned.menu.held_layout.is_none()
            {
                owned.menu.held_layout = Some((place.clone(), owned.menu.grid.get(place).cloned()));
            }
            if step.abort {
                if let Some((place, was)) = owned.menu.held_layout.take() {
                    match was {
                        Some(layout) => owned.menu.grid.insert(place, layout),
                        None => owned.menu.grid.remove(&place),
                    };
                }
            } else if step.gesture.is_none() {
                owned.menu.held_layout = None;
            }
            owned.menu.head = step.gesture;
            let mut told = None;
            if let Some(change) = step.change {
                if step.emit {
                    told = Some((change.key.clone(), change.layout.to_text()));
                }
                owned.menu.grid.insert(change.place, change.layout);
            }
            if let Some((place, choice)) = step.sort {
                owned.menu.sort.insert(place, choice);
            }
            if before == head_picture(&owned.menu) {
                return Ok(told);
            }
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
                told,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)?;
        Ok(told)
    }

    /// The host did not keep a layout it was told (`InputOutcome::GridLayoutChanged`): the window forgets the layout it changed for that grid and is
    /// drawn again with the layout of the host, so it never keeps a layout that was refused.
    ///
    /// # Errors
    /// `window-unknown` for a window that is not this subject's.
    pub fn layout_refused(&self, window: WindowRef, key: &GridKey) -> Result<(), EngineRefusal> {
        let (subject, actor) = self.parts()?;
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(&subject, window)?;
            let places = owned
                .drawn
                .as_ref()
                .map(|drawn| drawn.composed.places_of(key))
                .unwrap_or_default();
            let mut changed = false;
            for place in places {
                changed |= owned.menu.grid.remove(&place).is_some();
            }
            if !changed {
                return Ok(());
            }
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, &actor, surface, marked)?;
        self.store_drawn(&subject, &actor, window, &state, drawn, Commit::Keep)
    }
}
