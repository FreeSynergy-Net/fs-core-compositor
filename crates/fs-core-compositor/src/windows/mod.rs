//! The window table: the real implementation of the entry contract `fs_core_compositor_contract::Engine`. ONE table holds the
//! windows of ALL subjects of the person session (many windows, many programs, the same compositor); every word is answered for
//! the subject of the stamp only. Data only: no rpc, socket, process, registry read or drawing; everything the table needs from
//! outside comes through the four ports of [`ports`] ([`DescriptionSource`], [`Door`], [`Clock`], [`Renderer`]).
//!
//! Pattern: Facade over a table (`table`), a bounded per-subject ring (`ring`), limits as data (`limits`) and the ports (`ports`);
//! the words of the contract are in `words`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod action;
mod actor;
mod compositor;
mod connection;
mod copy;
mod cursor;
mod decide;
mod fit;
mod head;
mod head_menu;
mod input;
mod key_event;
mod limits;
mod place;
mod ports;
mod present;
mod redraw;
mod report;
mod ring;
mod scroll;
mod size;
mod state;
mod table;
mod typed;
mod words;

pub use action::{
    ActionAnswer, ActionParam, ActionRequest, ActionSink, ActionTarget, CompositorEvent,
    InputOutcome, ParamValue,
};
pub use actor::{ACTOR_NAME_MAX, Actor, ActorKind, ActorName};
pub use compositor::{Compositor, Parts, PortSet, Ports, StampedView};
pub use connection::{Connection, Drawer};
pub use limits::{
    CompositorLimits, QUIET_TIME_CODE_FLOOR, RING_CODE_CEILING, SUBJECTS_CODE_CEILING,
    WINDOWS_CODE_CEILING,
};
pub use ports::{Clock, DescriptionSource, Door, Moment, NonceSource, Resolved, Views};
pub use redraw::Redrawn;
