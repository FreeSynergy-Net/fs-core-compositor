//! What the typing of a window hands on: the parameters of a press (one text per typing place that carries a field) and what a report of the
//! engine or a typed text comes to for the node it is about.
//!
//! Pattern: Pure decisions over the composed window.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Gesture, NodeId};

use super::decide::{Edit, Local, Next};
use crate::compose::Composed;

/// The parameters of a press: one text per typing place that carries a field, named like the field: what was typed, else what the record
/// showed. A place with neither hands over nothing.
pub(super) fn params_of(composed: &Composed, local: &Local<'_>) -> Vec<super::action::ActionParam> {
    composed
        .inputs()
        .iter()
        .filter_map(|input| {
            let value = local
                .typed
                .get(&input.place)
                .or(input.shown.as_ref())?
                .clone();
            let name = crate::description::Name::parse(&input.field)?;
            Some(super::action::ActionParam {
                name,
                value: super::action::ParamValue::Text(value),
            })
        })
        .collect()
}

/// What a change or a moved cursor reported by the engine for `node` comes to (none when the node is no typing place).
pub(super) fn report_next(composed: &Composed, node: NodeId, gesture: Gesture) -> Next {
    let Some(place) = composed.focusable(node) else {
        return Next::Nothing;
    };
    match gesture {
        Gesture::Edited(edited) => Next::Edited(place.clone(), Box::new(edited)),
        Gesture::Selected(selected) => Next::Selected(place.clone(), selected),
        _ => Next::Nothing,
    }
}

/// What typing in the node comes to: the text of its place changes (none when the node is no typing place).
pub(super) fn type_next(composed: &Composed, node: NodeId, edit: Edit) -> Next {
    composed
        .focusable(node)
        .map_or(Next::Nothing, |place| Next::Type(place.clone(), edit))
}
