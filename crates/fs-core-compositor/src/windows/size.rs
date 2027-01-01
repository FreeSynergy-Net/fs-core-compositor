//! The size of a window: the person drags the edge of the window, the host tells the compositor the new size and the window is composed
//! again at it (the scene is laid out for the size, so a window that grows shows more and one that shrinks fits its places again).
//!
//! Pattern: State setter of the window table (a moved state, published as a window event).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineRefusal, Size, WindowRef};

use super::compositor::{Ports, StampedView};
use super::present::Commit;

impl<P: Ports> StampedView<P> {
    /// The window `window` becomes `size` and is drawn again at it; nothing happens when the size is the same.
    ///
    /// # Errors
    /// `delegation-required` for the plain stamp, `window-unknown` for a window that is not this subject's, `size-too-large` above the
    /// ceiling of the table, and what the draw refuses.
    pub fn resize(&self, window: WindowRef, size: Size) -> Result<(), EngineRefusal> {
        let (subject, actor) = self.parts()?;
        let size = self.within_ceiling(size)?;
        let (moved, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(&subject, window)?;
            if owned.state.size == size {
                return Ok(());
            }
            let mut moved = owned.state.clone();
            moved.size = size;
            (moved, owned.drawn.as_ref().map(|d| d.target), owned.marked)
        };
        let (drawn, _) = self.present(window, &moved, &actor, surface, marked)?;
        self.store_drawn(
            &subject,
            &actor,
            window,
            &moved,
            drawn,
            Commit::Moved(moved.clone()),
        )
    }
}
