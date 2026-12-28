//! The layout primitives of the compositor: pure functions over plain values that place panels in a frame. [`fit`] holds the sizes of a
//! panel (merged from contract, theme, layout and person) and [`flow`] lays panels in reading order in lines: they shrink to their smallest
//! width before they wrap. Nothing here draws, reads a file or knows a toolkit; the compose code asks these functions and sets the
//! geometry of the nodes from the answer. The sibling `compose::layout` keeps the equal share of an area; this module is the
//! rule of the frame `flow`.
//!
//! Pattern: Facade (one module per primitive; the logic is in the files).
//!
//! Written with AI help (Claude Sonnet 5.5).

pub mod fit;
pub mod flow;
