//! Compose: ONE pure function [`compose`] turns a page of a description, the records read through the sources port and the facts of the
//! window (size, real or sample data, who acts) into a [`Scene`] of the engine contract plus the private routes that map an opaque node
//! back to its record and command. No engine, no port and no clock is used here.
//!
//! What the scene holds: only DISPLAYED values (secrets are `Masked`), opaque node ids, geometry. The routes (node to record, source and
//! command) stay inside the compositor ([`Composed`]); the engine never sees a record id. The trusted layer (frame with the program
//! identity, AI mark, safe zone) is filled ONLY here, from the facts of the window, never from the description: a description that names a
//! block with the trusted prefix is refused.
//!
//! Pattern: Builder (description to scene) over a pure layout; refusals are coded ([`ComposeCode`]).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod block_parts;
mod blocks;
mod build;
mod detail;
mod edit_state;
mod face;
mod field_kinds;
mod fit_all;
mod flow_frame;
mod grid_layouts;
mod head_menu;
mod head_menu_nodes;
mod head_press;
mod head_words;
mod keys;
pub(crate) use keys::{gesture_name, typing_takes};
mod columns;
mod copy_cells;
mod layout;
mod live;
mod menu;
mod menu_entry;
mod note;
mod pointer;
mod record_block;
mod record_list;
mod records;
mod refusal;
mod reserved;
mod routes;
mod rows;
mod run;
mod settings;
mod settings_caps;
mod sort_icons;
pub use settings_caps::{
    CELLS_CODE_CEILING, FACTS_CODE_CEILING, FIELDS_CODE_CEILING, ITEMS_CODE_CEILING,
};
pub(crate) use typing::TYPED_MAX;
mod shared_texts;
mod shell_words;
mod split_frame;
mod standard;
mod table_block;
mod table_drag;
mod table_grid;
mod table_scroll;
mod tile_grid;
mod typing;

pub use columns::{HeadHit, LayoutChange};
pub use copy_cells::{CellHit, CopyScope};
pub use edit_state::PlaceEdit;
pub use face::ProgramIdentity;
pub use field_kinds::{FieldKind, FieldKinds, KindCheck, KindLink};
pub use head_menu::{HeadAction, HeadMenu};
pub use live::{LiveTexts, view_names};
pub use menu::{HeadGesture, MenuState, SortChoice};
pub use note::{ComposeNote, NoteCode};
pub use pointer::Resized;
pub use refusal::{ComposeCode, ComposeRefusal};
pub use routes::Composed;
pub(crate) use routes::Route;
pub use run::{BlockSupport, ComposeInput, compose, source_form};
pub use settings::ComposeSettings;
pub use shared_texts::SharedTexts;
pub use shell_words::ShellWord;
