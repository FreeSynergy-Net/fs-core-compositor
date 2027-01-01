//! What one input comes to: the pure decision over the composed window and the window-local facts (open lines, focus, selection, scroll),
//! made under the lock of the table and done after it by `input`. A press opens or closes a line, gives or takes the focus, selects an
//! item or hands off the route of the node; a key is a window shortcut or moves the focus; a wheel step scrolls a list.
//!
//! Pattern: Command hand-off (the decision builds the request; the compositor decides nothing about the action itself).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::WindowRef;
use fs_core_engine::{BlockName, Gesture, Node, NodeId, Point, Scene};
use fs_core_value::Reference;

use super::action::{ActionRequest, ActionTarget};
use super::head::{HeadStep, head_move, head_release, step};
use crate::compose::{Composed, HeadGesture, Resized, SortChoice};
use crate::description::ElementId;

/// What one input comes to, decided under the lock and done after it.
pub(super) enum Next {
    Nothing,
    Open(Vec<ElementId>),
    Focus(Option<ElementId>),
    /// A press on an item with a record that no action handles: it is selected.
    Select(Reference),
    /// A line that needs a selection was pressed while the selected record is no longer drawn: nothing is handed off, the selection goes.
    Deselect,
    /// A list scrolls: its place and the first item shown.
    Scroll(ElementId, usize),
    /// The person typed into a typing place: its place and what changed.
    Type(ElementId, Edit),
    /// The engine reports a change of the text of a typing place (live editing of the engine contract).
    Edited(ElementId, Box<fs_core_engine::Edited>),
    /// The engine reports a moved cursor or selection of a typing place.
    Selected(ElementId, fs_core_engine::Selected),
    /// The head menu opens (or closes: none); only the window state changes.
    HeadMenu(Option<crate::compose::HeadMenu>),
    /// A line of the head menu was pressed: what it made, and whether the menu stays open (a check line: several columns in one go).
    HeadLine(Box<super::head::HeadStep>, bool),
    /// The line "best fit" of the head menu: every drawn column of the table is fitted (the engine measures), and the menu closes.
    FitAll(ElementId),
    /// A copy line of the menu of a cell was pressed: the table, the row, the field and what is copied; the menu closes.
    Copy(ElementId, String, String, crate::compose::CopyScope),
    /// A column is fitted to its widest text (the engine measures).
    Fit(Box<super::fit::FitAsk>),
    /// A table scrolls sideways: its place and how many pixels it is moved left.
    ScrollX(ElementId, u32),
    /// A table is sorted by a column: its place and the choice.
    Sort(ElementId, SortChoice),
    /// The pointer on a column head: what it holds now and what that made (a new layout, a sort).
    Head(Box<HeadStep>),
    /// A divider moved (what the state becomes, when it changes) and the divider the pointer holds from now on (none after the release).
    Resize(Option<Resized>, Option<usize>),
    /// The request to hand off, whether the menu closes after it, and the record a press on an item selects.
    Hand(Box<ActionRequest>, bool, Option<Reference>),
}

/// What typing did to the text of a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Edit {
    /// Text was typed at the end.
    Append(String),
    /// The last character was deleted.
    Backspace,
}

/// The window-local facts an input is decided with.
pub(super) struct Local<'a> {
    pub(super) open: &'a [ElementId],
    pub(super) focus: Option<&'a ElementId>,
    /// What was typed, by place (handed over as the parameters of a press).
    pub(super) typed: &'a std::collections::BTreeMap<ElementId, String>,
    /// The first shown item of each list that does not fit, by place (what a page key moves from).
    pub(super) scroll: &'a std::collections::BTreeMap<ElementId, usize>,
    pub(super) selection: Option<&'a Reference>,
    pub(super) sort: &'a std::collections::BTreeMap<ElementId, SortChoice>,
    pub(super) drag: Option<usize>,
    pub(super) head: Option<&'a HeadGesture>,
    /// The head menu is open.
    pub(super) head_menu: bool,
    /// The actor is a person's own starter, not an AI or a machine seat: only then a cell offers the copy.
    pub(super) person: bool,
    pub(super) window: WindowRef,
}

/// The parameters of a press: one text per typing place that carries a field, named like the field: what was typed, else what the record
/// showed. A place with neither hands over nothing.
fn params_of(composed: &Composed, local: &Local<'_>) -> Vec<super::action::ActionParam> {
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

/// The hand-off of a route: its condition is checked again against the selection of the window (it may have gone since the draw), and a
/// command that needs a selection acts on the selected record, but only while that record is an item of the scene that is drawn now: a
/// selection of a record the person no longer sees hands off nothing and is dropped.
fn hand(
    route: &crate::compose::Route,
    composed: &Composed,
    local: &Local<'_>,
    select: Option<Reference>,
) -> Next {
    if route.needs_selection {
        match local.selection {
            None => return Next::Nothing,
            Some(record) if !composed.draws(record) => return Next::Deselect,
            Some(_) => {}
        }
    }
    let record = if route.needs_selection {
        local.selection.cloned()
    } else {
        route.record.clone()
    };
    Next::Hand(
        Box::new(ActionRequest {
            window: local.window,
            target: match &route.shell {
                Some(word) => ActionTarget::Word {
                    module: word.module().clone(),
                    word: word.clone(),
                },
                None => ActionTarget::Command {
                    source: route.source,
                    command: route.command.clone(),
                },
            },
            record,
            params: params_of(composed, local),
            confirm: route.confirm,
        }),
        !local.open.is_empty(),
        select,
    )
}

/// What a press on `node` comes to: it opens or closes a line, closes an open menu (a press outside is consumed), gives or takes the
/// focus, selects an item, or hands off the route of the node.
pub(super) fn press_next(composed: &Composed, node: NodeId, local: &Local<'_>) -> Next {
    let menu_open = !local.open.is_empty();
    if let Some(path) = composed.opener(node) {
        // a press on the line that is open closes it (and what is below it); otherwise it opens that path
        if local.open == path {
            Next::Open(path[..path.len() - 1].to_vec())
        } else {
            Next::Open(path.to_vec())
        }
    } else if menu_open && !composed.is_menu(node) {
        // a press outside the menu closes it and is consumed: it never reaches the place under the menu
        Next::Open(Vec::new())
    } else if let Some(place) = composed.focusable(node) {
        // a press on a node of a typing block gives it the focus
        Next::Focus(Some(place.clone()))
    } else if let Some((place, choice)) = composed.sort_for_press(node, local.sort) {
        // a press on the head of a column sorts the table by it: the first press ascending, the next on the same head the other way round
        Next::Sort(place, choice)
    } else if let Some(route) = composed.route(node) {
        // a press on an item also selects it (after the hand-off)
        hand(route, composed, local, composed.item_record(node).cloned())
    } else if let Some(record) = composed.item_record(node) {
        Next::Select(record.clone())
    } else if local.focus.is_some() && !composed.is_menu(node) {
        // a press on something that cannot take the focus takes it away
        Next::Focus(None)
    } else {
        Next::Nothing
    }
}

/// What a pointer gesture comes to over the composed window by its position alone: a press on a divider takes hold of it, the moves and the
/// release that follow drag it; a press on a column head takes hold of the head (a release without a move sorts, a drag of its border resizes the
/// column, a drag of the head moves it). None when the gesture is none of these (the node the engine found decides). The compositor does this
/// itself, so that it never depends on the engine finding the nodes of a slot list.
pub(super) fn pointer_next(
    composed: &Composed,
    gesture: &Gesture,
    local: &Local<'_>,
) -> Option<Next> {
    if matches!(gesture, Gesture::DoubleClick(_)) && (local.head.is_some() || local.drag.is_some())
    {
        // a double click while a head or a divider is held is no fit: the drag goes on (nothing is cleared)
        return Some(Next::Nothing);
    }
    if let Some(next) = super::fit::fit_next(composed, gesture) {
        return Some(next);
    }
    match gesture {
        Gesture::ContextRequest(point) => {
            return Some(super::head_menu::context_next(
                composed,
                *point,
                local.person,
            ));
        }
        Gesture::Press(point) if local.head_menu => {
            return Some(super::head_menu::press_next(composed, *point));
        }
        _ => {}
    }
    let grab = |index: usize, point: Point, release: bool| {
        Next::Resize(composed.resized(index, point), (!release).then_some(index))
    };
    if matches!(gesture, Gesture::FocusOut) && (local.head.is_some() || local.drag.is_some()) {
        // the pointer was lost mid-drag: the drag ends here. A column the drag changed but never told the host is given back; a divider
        // stays where the pointer left it (the place of a divider is view state of this window that nobody is told of)
        return Some(if local.drag.is_some() {
            Next::Resize(None, None)
        } else {
            Next::Head(Box::new(HeadStep {
                gesture: None,
                change: None,
                emit: false,
                sort: None,
                abort: true,
            }))
        });
    }
    if let Some(index) = local.drag {
        return match gesture {
            Gesture::Move(point) => Some(grab(index, *point, false)),
            Gesture::Release(point) => Some(grab(index, *point, true)),
            _ => None,
        };
    }
    match gesture {
        Gesture::Press(point) => {
            if let Some(index) = composed.divider_at(*point) {
                return Some(grab(index, *point, false));
            }
            let hit = composed.head_hit(*point)?;
            if !composed.can_change(&hit.place) {
                let choice = SortChoice::after_press(local.sort.get(&hit.place), &hit.field);
                return Some(Next::Sort(hit.place, choice));
            }
            Some(step(Some(if hit.border {
                HeadGesture::Resize {
                    place: hit.place,
                    field: hit.field,
                    left: hit.left,
                    right: hit.right,
                    grab: hit.right - point.x,
                }
            } else {
                HeadGesture::Click {
                    place: hit.place,
                    field: hit.field,
                    start: *point,
                }
            })))
        }
        Gesture::Move(point) => local.head.map(|held| head_move(composed, held, *point)),
        Gesture::Release(point) => local
            .head
            .map(|held| head_release(composed, held, *point, local)),
        _ => None,
    }
}

/// A key nobody typed with: a window shortcut when a menu line has it, else Tab and Shift+Tab move the focus.
pub(super) fn key_next(composed: &Composed, key: &str, local: &Local<'_>) -> Next {
    if key == "tab" || key == "shift-tab" {
        return composed
            .next_focus(local.focus, key == "shift-tab")
            .map_or(Next::Nothing, |place| Next::Focus(Some(place.clone())));
    }
    if let Some(next) = super::scroll::page_next(composed, key, local.scroll) {
        return next;
    }
    composed
        .shortcut(key)
        .map_or(Next::Nothing, |route| hand(route, composed, local, None))
}

/// The block of the node with this id in the scene.
pub(super) fn block_of(scene: &Scene, node: NodeId) -> Option<BlockName> {
    fn find(from: &Node, node: NodeId) -> Option<BlockName> {
        if from.id == node {
            return Some(from.block.clone());
        }
        from.children.iter().find_map(|child| find(child, node))
    }
    find(&scene.root, node)
}
