//! The text a person typed into a typing place: the compositor keeps it (window-local), shows it as the `value` of the node and hands it to
//! the sink as the parameters of a button press.
//!
//! Pattern: Builder (a node plus the window-local typed text).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Node, SlotValue};

use super::build::{Build, slot, text};
use super::refusal::ComposeRefusal;
use super::routes::InputField;
use crate::description::{BindFrom, BlockPlace, Name, Place};

/// The most characters one typing place holds (a bound, not a limit of the engine).
pub(crate) const TYPED_MAX: usize = 1024;

impl Build<'_> {
    /// A node of a typing block that is bound to a field: its `value` is what the person typed, when something was typed. The place is noted
    /// with the value the record showed, so that a press of a button can hand over every field of the form, typed or not.
    pub(super) fn typed_value(
        &mut self,
        mut node: Node,
        place: &Place,
        block: &BlockPlace,
    ) -> Result<Node, ComposeRefusal> {
        if !self.settings.typing_blocks.contains(&block.block) {
            return Ok(node);
        }
        // the words of the row: the form row draws its `label` (the title of the place in the description)
        if let Some(words) = block.title.as_ref().and_then(|key| self.message(key)) {
            node = node.with_slot(slot("label")?, SlotValue::Text(text(words, "label")?));
        }
        let Some((field, kind, secret)) = block.binds.iter().find_map(|bind| match &bind.from {
            BindFrom::Field { path, .. } if bind.slot.as_str() == "value" => {
                Some((path.as_str().to_owned(), bind.kind.clone(), bind.secret))
            }
            _ => None,
        }) else {
            return Ok(node);
        };
        let shown = node.slots.iter().find_map(|slot| match &slot.value {
            SlotValue::Text(shown) if slot.name.as_str() == "value" => {
                Some(shown.as_str().to_owned())
            }
            _ => None,
        });
        let has_shown = shown.is_some();
        self.inputs.push(InputField {
            place: place.element.clone(),
            field,
            shown,
        });
        // A secret field stays masked while it is typed into: the scene never holds the typed text of a secret (it would reach copy,
        // screenshots and the inspect view); the typed text goes to the sink only.
        let masked = secret
            || node
                .slots
                .iter()
                .any(|slot| slot.name.as_str() == "value" && slot.value == SlotValue::Masked);
        if secret && (self.menu.typed.contains_key(&place.element) || has_shown) {
            // a field the description marks as secret never shows text, typed or from the record
            node.slots.retain(|slot| slot.name.as_str() != "value");
            node = node.with_slot(slot("value")?, SlotValue::Masked);
        }
        if let Some(typed) = self.menu.typed.get(&place.element).filter(|_| !masked) {
            node.slots.retain(|slot| slot.name.as_str() != "value");
            node = node.with_slot(slot("value")?, SlotValue::Text(text(typed, "value")?));
        }
        self.kind_slots(node, kind.as_ref())
    }

    /// A field of a kind the host knows takes everything from the kind: the input hint, the refusal of the kind's own check (its words
    /// come from the shared texts, else the key itself) and the link of a valid text. A text that is empty is not checked here.
    fn kind_slots(&self, mut node: Node, kind: Option<&Name>) -> Result<Node, ComposeRefusal> {
        let Some((name, kind)) =
            kind.and_then(|name| Some((name, self.settings.field_kinds.get(name)?)))
        else {
            return Ok(node);
        };
        node = node.with_slot(
            slot("input-hint")?,
            SlotValue::Text(text(&kind.input_hint, "input-hint")?),
        );
        let shown = node.slots.iter().find_map(|slot| match &slot.value {
            SlotValue::Text(value) if slot.name.as_str() == "value" => {
                Some(value.as_str().to_owned())
            }
            _ => None,
        });
        let Some(shown) = shown.filter(|shown| !shown.trim().is_empty()) else {
            return Ok(node);
        };
        match (kind.check)(&shown) {
            Ok(_) => {
                if let Some(link) = kind.link.and_then(|link| link(&shown)) {
                    node = node.with_slot(slot("link")?, SlotValue::Text(text(&link, "link")?));
                }
            }
            Err(word) => {
                let key = format!("{}-{}", name.as_str(), kebab(&word));
                let words = Name::parse(&key)
                    .and_then(|key| {
                        self.settings
                            .shared_texts
                            .lookup(&key, &self.settings.language)
                    })
                    .unwrap_or(word.as_str());
                node = node.with_slot(slot("problem")?, SlotValue::Text(text(words, "problem")?));
            }
        }
        Ok(node)
    }
}

/// `MissingAt` as `missing-at`: the word of a problem as the key of its text.
fn kebab(word: &str) -> String {
    let mut out = String::new();
    for (index, c) in word.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if index > 0 {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}
