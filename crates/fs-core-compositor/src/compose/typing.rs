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
use crate::description::{BindFrom, BlockPlace, Place};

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
        let Some(field) = block.binds.iter().find_map(|bind| match &bind.from {
            BindFrom::Field { path, .. } if bind.slot.as_str() == "value" => {
                Some(path.as_str().to_owned())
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
        self.inputs.push(InputField {
            place: place.element.clone(),
            field,
            shown,
        });
        // A secret field stays masked while it is typed into: the scene never holds the typed text of a secret (it would reach copy,
        // screenshots and the inspect view); the typed text goes to the sink only.
        let masked = node
            .slots
            .iter()
            .any(|slot| slot.name.as_str() == "value" && slot.value == SlotValue::Masked);
        if let Some(typed) = self.menu.typed.get(&place.element).filter(|_| !masked) {
            node.slots.retain(|slot| slot.name.as_str() != "value");
            node = node.with_slot(slot("value")?, SlotValue::Text(text(typed, "value")?));
        }
        Ok(node)
    }
}
