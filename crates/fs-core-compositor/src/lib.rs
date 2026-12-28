//! `fs-core-compositor`: the compositor itself (plan, records, window, compose, actions). This first part is READ ONLY: the module
//! [`description`] holds the typed model of a frontend description and its ONE reader. The bind part (layout and catalog to plan)
//! comes next; the contract crates (`-contract`, `-sources`) never depend on this crate.
//!
//! The second part is the module [`windows`]: the window table, the real implementation of the entry contract.
//!
//! Pattern: Facade (one module per part of the compositor; `description` is the first, `windows` the second).
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

pub mod compose;
pub mod description;
pub mod layout;
pub mod windows;
