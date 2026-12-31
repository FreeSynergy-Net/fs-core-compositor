//! The keys the trusted layer keeps: the ONE table of the door (`fs-door-keys`: the OS chords and the reserved modifiers), the keys that
//! move the focus and the keys the settings add. A menu shortcut that names one is refused at compose.
//!
//! Pattern: Pure functions over the table and the settings; no state.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_object_shortcut::{Platform, Shortcut};

use super::settings::ComposeSettings;

/// The keys that move the focus: the window's own, never a menu shortcut.
const FOCUS_KEYS: [&str; 2] = ["Tab", "Shift+Tab"];

fn moves_focus(key: &Shortcut, platform: Platform) -> bool {
    FOCUS_KEYS
        .iter()
        .any(|text| Shortcut::parse(text).is_ok_and(|own| own.same_as(key, platform)))
}

/// Whether a shortcut is kept by the trusted layer on the platform of the settings: the ONE table of the door (`fs-door-keys`: the
/// chords of the platform and every combination with a modifier reserved there, `Primary` resolved first), a key that moves the focus or
/// a key the settings add. Settings only add, never remove. The answer of the door is the only rule: a shortcut written with `Primary` is
/// asked like any other once it is resolved.
pub(super) fn reserved(key: &Shortcut, settings: &ComposeSettings) -> bool {
    let platform = settings.platform;
    moves_focus(key, platform)
        || settings
            .reserved_keys
            .iter()
            .any(|extra| extra.same_as(key, platform))
        || fs_door_keys::ReservedKeys::builtin().is_reserved(key, platform)
}
