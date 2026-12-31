//! Keys: the table of shortcuts of a description (one route per combination, keyed by the shortcut RESOLVED for the platform: `Primary`
//! is Control or Meta there; a duplicate or a key the trusted layer keeps is refused at compose), the shortcut a key gesture of the engine
//! stands for, and the rule which keys a focused typing node takes. The notation is read by `fs-object-shortcut`, the reserved keys
//! are the answer of the door table (`fs-door-keys`).
//!
//! Pattern: Pure functions over the description; no state.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{HashMap, HashSet};

use super::refusal::{ComposeCode, ComposeRefusal, refuse};
use super::reserved::reserved;
use super::routes::Route;
use super::settings::ComposeSettings;
use fs_object_shortcut::{Modifiers, Platform, Shortcut};

use crate::description::{CommandName, Description, MenuKind, MenuLine};

const MODIFIERS: [&str; 4] = ["ctrl", "alt", "shift", "meta"];

/// The punctuation keys: the character of the shortcut notation and its name in the key names of the engine contract.
const PUNCTUATION: [(&str, &str); 12] = [
    (",", "comma"),
    (".", "period"),
    ("/", "slash"),
    (";", "semicolon"),
    ("'", "quote"),
    ("[", "bracket-left"),
    ("]", "bracket-right"),
    ("\\", "backslash"),
    ("=", "equal"),
    ("`", "backquote"),
    ("-", "minus"),
    ("+", "plus"),
];

/// A key gesture of the engine (the one spelling of its contract: modifiers in the order `ctrl`, `alt`, `shift`, `meta`, then the key, kebab,
/// joined by `-`) as a [`Shortcut`] with no `Primary`, or none when the key has no name of the shortcut notation. The table of shortcuts is
/// keyed by the shortcut resolved for the platform, so this is the lookup key of a press.
#[must_use]
pub(crate) fn shortcut_of_gesture(name: &str) -> Option<Shortcut> {
    let mut modifiers = Modifiers::default();
    let mut rest = name;
    while let Some((word, tail)) = rest.split_once('-') {
        match word {
            "ctrl" => modifiers.control = true,
            "alt" => modifiers.alt = true,
            "shift" => modifiers.shift = true,
            "meta" => modifiers.meta = true,
            _ => break,
        }
        rest = tail;
    }
    let key = PUNCTUATION
        .iter()
        .find(|(_, word)| *word == rest)
        .map_or_else(
            || rest.replace('-', ""),
            |(character, _)| (*character).to_owned(),
        );
    Shortcut::new(modifiers, &key).ok()
}

/// The key name of a gesture of the engine (already in the one spelling of the contract: modifiers in the order `ctrl`, `alt`, `shift`,
/// `meta`, then the key, kebab), trimmed and lower case; none when empty.
#[must_use]
pub(crate) fn gesture_name(name: &str) -> Option<String> {
    let name = name.trim().to_ascii_lowercase();
    (!name.is_empty()).then_some(name)
}

/// The editing keys a typing node takes (with no modifier but shift).
const EDITING: [&str; 10] = [
    "backspace",
    "delete",
    "arrow-left",
    "arrow-right",
    "arrow-up",
    "arrow-down",
    "home",
    "end",
    "enter",
    "space",
];
/// The clipboard and undo combinations a typing node takes.
const COMBOS: [&str; 6] = ["c", "v", "x", "a", "z", "y"];

/// Whether a focused node of a typing block takes this key (a normalized key): a printable key, an editing key (shift allowed), or a
/// clipboard combination of the platform (`Primary` there: `ctrl` on Linux and Windows, `meta` on Apple). Any other key (`ctrl-s`, `f5`,
/// `escape`) is not the node's and falls through to the window shortcuts.
#[must_use]
pub(crate) fn typing_takes(key: &str, platform: Platform) -> bool {
    let parts: Vec<&str> = key.split('-').collect();
    let held = parts
        .iter()
        .take_while(|part| MODIFIERS.contains(part))
        .count();
    // a combination of nothing but modifiers has no key; the base is what follows the modifiers
    let modifiers = parts[..held].join("-");
    let base = parts[held..].join("-");
    if base.is_empty() {
        return false;
    }
    let primary = Modifiers {
        primary: true,
        ..Modifiers::default()
    }
    .resolved(platform);
    let clipboard = if primary.meta { "meta" } else { "ctrl" };
    match modifiers.as_str() {
        "" | "shift" => base.chars().count() == 1 || EDITING.contains(&base.as_str()),
        held if held == clipboard => COMBOS.contains(&base.as_str()),
        _ => false,
    }
}

fn walk(
    lines: &[MenuLine],
    selection: bool,
    description: &Description,
    settings: &ComposeSettings,
    table: &mut HashMap<Shortcut, Route>,
    seen: &mut HashSet<Shortcut>,
) -> Result<(), ComposeRefusal> {
    for line in lines {
        super::standard::check_word(line)?;
        let selection = selection || super::menu::needs_selection(line.on.as_ref());
        if let Some(shortcut) = &line.shortcut {
            let bad = || refuse(ComposeCode::ShortcutBad, "key", shortcut.as_str());
            let written = Shortcut::parse(shortcut.as_str()).map_err(|_| bad())?;
            // `Primary` is resolved for the platform, then the key is asked like any other: the table is keyed by what the press is
            let key = Shortcut::new(
                written.modifiers().resolved(settings.platform),
                written.key(),
            )
            .map_err(|_| bad())?;
            if reserved(&key, settings) {
                return Err(refuse(ComposeCode::ShortcutReserved, "key", &key.aria()));
            }
            if !seen.insert(key.clone()) {
                return Err(refuse(ComposeCode::ShortcutDuplicate, "key", &key.aria()));
            }
            if let (MenuKind::Command, Some((source, command))) = (line.kind, &line.command) {
                let route = Route {
                    source: *source,
                    record: None,
                    command: command.clone(),
                    confirm: line.confirm || confirm_of(description, *source, command),
                    needs_selection: selection,
                    shell: super::standard::shell_of(line),
                };
                table.insert(key, route);
            }
        }
        walk(
            &line.children,
            selection,
            description,
            settings,
            table,
            seen,
        )?;
    }
    Ok(())
}

/// The confirm word of a command: the one of the action that declares the same command of the same source.
pub(crate) fn confirm_of(description: &Description, source: u32, command: &CommandName) -> bool {
    description
        .actions
        .iter()
        .any(|a| a.source == source && &a.command == command && a.confirm)
}

/// The shortcuts of a description: one route per combination, whether the menu is open or not.
///
/// # Errors
/// `shortcut-bad`, `shortcut-reserved`, `shortcut-duplicate` and `shell-word-unknown` (see [`ComposeCode`]).
pub(crate) fn shortcut_table(
    description: &Description,
    settings: &ComposeSettings,
) -> Result<HashMap<Shortcut, Route>, ComposeRefusal> {
    let mut table = HashMap::new();
    let mut seen = HashSet::new();
    walk(
        &super::standard::expanded(&description.menu, settings.platform),
        false,
        description,
        settings,
        &mut table,
        &mut seen,
    )?;
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::{shortcut_of_gesture, typing_takes};
    use fs_object_shortcut::{Platform, Shortcut};

    fn same(gesture: &str, written: &str) -> bool {
        shortcut_of_gesture(gesture) == Some(Shortcut::parse(written).unwrap())
    }

    #[test]
    fn a_gesture_of_the_engine_is_the_shortcut_it_names() {
        assert!(same("ctrl-s", "Control+S"));
        assert!(same("ctrl-shift-s", "shift+ctrl+s"));
        assert!(same("ctrl-alt-meta-x", "Meta+Alt+Control+X"));
        assert!(same("page-down", "PageDown"));
        assert!(same("arrow-left", "ArrowLeft"));
        assert!(same("f2", "F2"));
        assert!(same("shift-tab", "Shift+Tab"));
        assert!(same("ctrl-comma", "Control+,"));
        assert!(same("ctrl-plus", "Control++"));
        assert!(same("space", "Space"));
        assert_eq!(shortcut_of_gesture("ctrl-nothing-known"), None);
        assert_eq!(shortcut_of_gesture(""), None);
    }

    /// The rule: a focused typing node takes what is typed (plain and shifted characters, editing keys, the clipboard combinations); a
    /// combination with any other modifier, a function key and escape are not typing and fall through to the window shortcuts.
    #[test]
    fn a_typing_node_takes_typing_keys_and_lets_the_shortcuts_through() {
        for typed in [
            "s",
            "shift-s",
            "7",
            "backspace",
            "enter",
            "arrow-left",
            "shift-arrow-right",
            "ctrl-c",
            "ctrl-v",
            "ctrl-a",
            "ctrl-z",
            "space",
        ] {
            assert!(typing_takes(typed, Platform::Linux), "{typed} is typing");
        }
        for shortcut in [
            "ctrl-s",
            "ctrl-shift-a",
            "ctrl-alt-s",
            "f2",
            "escape",
            "alt-s",
            "meta-c",
            "ctrl-o",
        ] {
            assert!(
                !typing_takes(shortcut, Platform::Linux),
                "{shortcut} is a shortcut"
            );
        }
    }

    /// On Apple the clipboard combinations are `meta-*` (Cmd), and `ctrl-c` is the shortcut that falls through there.
    #[test]
    fn on_apple_the_clipboard_keys_are_the_meta_ones() {
        for typed in [
            "meta-c", "meta-v", "meta-x", "meta-a", "meta-z", "s", "shift-s",
        ] {
            assert!(
                typing_takes(typed, Platform::Apple),
                "{typed} is typing on Apple"
            );
        }
        for shortcut in ["ctrl-c", "ctrl-v", "meta-s", "meta-o", "alt-c"] {
            assert!(
                !typing_takes(shortcut, Platform::Apple),
                "{shortcut} is a shortcut on Apple"
            );
        }
        assert!(
            !typing_takes("meta-c", Platform::Linux),
            "meta-c is no clipboard key off Apple"
        );
        assert!(!typing_takes("meta-c", Platform::Windows));
    }
}
