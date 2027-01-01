//! A key that the engine routed to a node: the focused typing node takes the keys it types with (a backspace edits its text), every other
//! key is a window shortcut when a menu line has it, and the automatic repeat of a held key is nothing.
//!
//! Pattern: Pure decision over the composed window.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Gesture, SceneEvent};

use super::decide::{Edit, Local, Next, block_of, key_next};
use super::report::{report_next, type_next};
use crate::compose::{ComposeSettings, Composed, gesture_name, typing_takes};

/// Whether the gesture is a key or typed text.
pub(super) fn keys_or_text(gesture: &Gesture) -> bool {
    matches!(
        gesture,
        Gesture::Key { .. } | Gesture::TextInput(_) | Gesture::Edited(_) | Gesture::Selected(_)
    )
}

/// What a key or typed text routed to a node comes to.
pub(super) fn client_input_next(
    composed: &Composed,
    event: SceneEvent,
    settings: &ComposeSettings,
    local: &Local<'_>,
) -> Next {
    let node = event.node;
    match event.gesture {
        Gesture::TextInput(typed) => {
            type_next(composed, node, Edit::Append(typed.as_str().to_owned()))
        }
        Gesture::Key { key, repeat } => {
            let key = gesture_name(key.as_str()).unwrap_or_default();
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
        report @ (Gesture::Edited(_) | Gesture::Selected(_)) => report_next(composed, node, report),
        _ => Next::Nothing,
    }
}
