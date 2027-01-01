//! The connection to the engine: the compositor opens ONE, with the audience `Compositor`; a scene is checked for that audience
//! (`Scene::check_for`) and only then drawn. The audience is data of the connection, set where the connection is made (the real host
//! takes it from the verified stamp), never from a window or a description.
//!
//! Pattern: Adapter (an `EngineDraw` behind the port [`Drawer`] of the compositor).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::sync::atomic::{AtomicU64, Ordering};

use fs_core_engine::{
    ClipText, ConnectionAudience, Cursor, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    NodeId, Scene, SceneCode, SceneRefusal, SetText, refuse,
};

/// The port of the compositor to the engine: what it can draw, a new target per window, one draw call, and forgetting a target.
///
/// Pattern: Port. An implementer checks every scene for the audience of its connection before the engine sees it.
pub trait Drawer: Send + Sync {
    /// What the engine can draw (asked once).
    fn capabilities(&self) -> EngineCapabilities;

    /// A new surface for a window; the target is opaque and belongs to this connection.
    fn open_target(&self) -> DrawTarget;

    /// Draws `scene` on `target`.
    ///
    /// # Errors
    /// Every refusal of `Scene::check_for` and of the engine.
    fn draw(&self, target: DrawTarget, scene: &Scene) -> Result<Frame, SceneRefusal>;

    /// The engine drops everything of `target` (the window is gone).
    fn forget(&self, target: DrawTarget);

    /// The width of the widest cell of the column `column` of the grid node `node` as the engine drew it on `target` (the best fit of a
    /// column); none when the engine cannot measure or the node or column does not exist. The default is none.
    fn fit_width(&self, _target: DrawTarget, _node: NodeId, _column: u32) -> Option<u32> {
        None
    }

    /// The shape of the pointer over the window of `target` (the engine draws it; one that has none ignores it). The default does nothing.
    fn set_cursor(&self, _target: DrawTarget, _cursor: Cursor) {}

    /// The host sets the text of an editable node of the window of `target` (the whole text with its revision; the engine shows it and from
    /// then on reports edits against that revision). An engine that does not edit ignores it. The default does nothing.
    fn set_text(&self, _target: DrawTarget, _node: NodeId, _text: SetText) {}

    /// Hands a text to the clipboard of the window of `target` (only on a person's press: the copy of a grid; there is no read and no paste).
    /// The default refuses like an engine without a clipboard.
    ///
    /// # Errors
    /// `clipboard-unsupported` by default; the refusal of the engine otherwise.
    fn set_clipboard(&self, _target: DrawTarget, _text: ClipText) -> Result<(), SceneRefusal> {
        Err(refuse(SceneCode::ClipboardUnsupported))
    }
}

/// A [`Drawer`] over an `EngineDraw`: one connection with a fixed audience and a counter for targets.
#[derive(Debug)]
pub struct Connection<E> {
    engine: E,
    audience: ConnectionAudience,
    next_target: AtomicU64,
}

impl<E: EngineDraw> Connection<E> {
    /// The connection of the compositor (`audience` is `Compositor` for it; any other audience gets no trusted layer through).
    #[must_use]
    pub fn new(engine: E, audience: ConnectionAudience) -> Self {
        Self {
            engine,
            audience,
            next_target: AtomicU64::new(1),
        }
    }
}

impl<E: EngineDraw + Send + Sync> Drawer for Connection<E> {
    fn capabilities(&self) -> EngineCapabilities {
        self.engine.capabilities()
    }

    fn open_target(&self) -> DrawTarget {
        DrawTarget(self.next_target.fetch_add(1, Ordering::Relaxed))
    }

    fn draw(&self, target: DrawTarget, scene: &Scene) -> Result<Frame, SceneRefusal> {
        self.engine.draw(target, scene.check_for(self.audience)?)
    }

    fn forget(&self, target: DrawTarget) {
        self.engine.forget(target);
    }

    fn fit_width(&self, target: DrawTarget, node: NodeId, column: u32) -> Option<u32> {
        self.engine.fit_width(target, node, column)
    }

    fn set_cursor(&self, target: DrawTarget, cursor: Cursor) {
        self.engine.set_cursor(target, cursor);
    }

    fn set_text(&self, target: DrawTarget, node: NodeId, text: SetText) {
        // an unknown target or node is a no-op of the engine; a text the engine refuses (over the ceiling) was bounded by the host before
        drop(self.engine.set_text(target, node, text));
    }

    fn set_clipboard(&self, target: DrawTarget, text: ClipText) -> Result<(), SceneRefusal> {
        self.engine.set_clipboard(target, text)
    }
}
