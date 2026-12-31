//! The menu of a column head: a right click opens it at the pointer, a press on one of its lines does that line (hide, add, sort, best fit, reset); a check line leaves it open, the others close
//! it, every other press, the escape key and a lost focus only close it. What a line does is decided here from the composed window; the
//! window keeps only which head the menu stands at.
//!
//! Pattern: Command (a line is one action over a column) and a window-local state setter.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineRefusal, WindowRef};
use fs_core_engine::Point;

use super::actor::Actor;
use super::compositor::{Ports, StampedView};
use super::decide::Next;
use super::head::HeadStep;
use crate::compose::{Composed, HeadAction, HeadMenu};

/// What a right click comes to: the menu of the head under the pointer when the table can change its columns, or the copy menu of the cell
/// under it when the actor is a person; nothing else.
pub(super) fn context_next(composed: &Composed, point: Point, person: bool) -> Next {
    if let Some(hit) = composed.head_hit(point) {
        return if composed.can_change(&hit.place) {
            Next::HeadMenu(Some(HeadMenu {
                place: hit.place,
                field: hit.field,
                at: point,
                row: None,
                sub_open: false,
            }))
        } else {
            Next::Nothing
        };
    }
    // a cell of the body offers the copy, to a person only: an AI or machine seat gets no entry
    match composed.cell_hit(point) {
        Some(cell) if person => Next::HeadMenu(Some(HeadMenu {
            place: cell.place,
            field: cell.field,
            at: point,
            row: Some(cell.row),
            sub_open: false,
        })),
        _ => Next::Nothing,
    }
}

/// What a press comes to while the head menu is open: the action of the line under it, or the close of the menu (the press is consumed). A
/// line whose entry says so (`stays_open`: the checks) leaves the menu open, so several columns can be changed in one go; the window has no
/// rule of its own.
pub(super) fn press_next(composed: &Composed, point: Point) -> Next {
    let Some((action, stays_open)) = composed.head_line_at(point) else {
        return Next::HeadMenu(None);
    };
    let mut step = HeadStep {
        gesture: None,
        change: None,
        emit: true,
        sort: None,
        abort: false,
    };
    match action {
        HeadAction::Hide(place, field) => {
            step.change = composed.hidden_layout(&place, &field, true);
        }
        HeadAction::Show(place, field) => {
            step.change = composed.hidden_layout(&place, &field, false);
        }
        HeadAction::Sort(place, choice) => step.sort = Some((place, choice)),
        HeadAction::Locked => return Next::Nothing,
        HeadAction::Submenu(menu) => return Next::HeadMenu(Some(menu)),
        HeadAction::Copy(place, row, field, scope) => {
            return Next::Copy(place, row, field, scope);
        }
        HeadAction::BestFit(place) => return Next::FitAll(place),
        HeadAction::Reset(place) => step.change = composed.reset_layout(&place),
    }
    Next::HeadLine(Box::new(step), stays_open)
}

impl<P: Ports> StampedView<P> {
    /// The head menu of `window` becomes `menu` (none closes it), and the window is drawn again; nothing happens when it is the same.
    pub(super) fn set_head_menu(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        menu: Option<HeadMenu>,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.head_menu == menu {
                return Ok(());
            }
            owned.menu.head_menu = menu;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(
            subject,
            actor,
            window,
            &state,
            drawn,
            super::present::Commit::Keep,
        )
    }
}
