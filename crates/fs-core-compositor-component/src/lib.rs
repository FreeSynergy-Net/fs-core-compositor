//! `fs-core-compositor-component`: the engine-free description of the building blocks a frontend names. A block is a typed name plus its slots (what
//! it takes), parts, states and variants, as DATA read from the contract file; nothing here draws. A drawer per engine lives in its own
//! crate and is found by the block name.
//!
//! First light: `empty-state`, `form-field`, `select`, `table`, `detail-page` and `grid`; for the cases of the first goal also `board`,
//! `board-card` and `text`. The window frame is NOT a block: only the compositor draws it (trusted layer of `fs-core-engine-contract`).
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

pub mod avatar;
mod block;
pub mod board;
mod catalog;
pub mod checklist;
pub mod detail_page;
pub mod empty_state;
pub mod form_field;
pub mod gantt;
mod gantt_chart;
pub mod grid;
pub mod grid_copy;
pub mod grid_field;
pub mod grid_head_menu;
pub mod grid_layout;
mod name;
pub mod partial_notice;
pub mod select;
pub mod table;
pub mod text;

pub use block::{Block, PartOutline, Slot, SlotKind};
pub use catalog::{Catalog, CatalogProblem, FIRST_LIGHT};
pub use gantt_chart::Gantt;
pub use name::{BlockName, NameProblem};
