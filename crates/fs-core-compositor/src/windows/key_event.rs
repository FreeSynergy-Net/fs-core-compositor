//! A key that the engine routed to a node: the focused typing node takes the keys it types with (a backspace edits its text), every other
//! key is a window shortcut when a menu line has it, and the automatic repeat of a held key is nothing.
//!
//! Pattern: Pure decision over the composed window.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::NodeId;

use super::decide::{Edit, Local, Next, block_of, key_next, type_next};
use crate::compose::{ComposeSettings, Composed, gesture_name, typing_takes};

/// What the key `key` (with its `repeat` flag) routed to `node` comes to.
pub(super) fn client_key_next(
    composed: &Composed,
    node: NodeId,
    (key, repeat): (&str, bool),
    settings: &ComposeSettings,
    local: &Local<'_>,
) -> Next {
    let key = gesture_name(key).unwrap_or_default();
    let typing = block_of(composed.scene(), node)
        .is_some_and(|block| settings.typing_blocks.contains(&block));
    if typing && key == "backspace" {
        type_next(composed, node, Edit::Backspace)
    } else if (typing && typing_takes(&key, settings.platform)) || repeat {
        Next::Nothing
    } else {
        key_next(composed, &key, local)
    }
}
