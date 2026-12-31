//! What a scroll step over a node comes to: a list or a table that does not fit moves its first shown item (vertical steps), a table wider
//! than its area moves sideways (horizontal steps).
//!
//! Pattern: Pure decision over the composed window.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::NodeId;

use super::decide::Next;
use crate::compose::Composed;
use crate::description::ElementId;

/// A scroll step over a node of a list that does not fit: `vertical` > 0 moves down (the first shown item grows by that many, never past
/// the last page), < 0 moves up (never before the first item). A table wider than its area takes a `horizontal` step first (40 px a step, never
/// past the end, negative steps move back); when one gesture carries both steps, the sideways step wins on such a table and the vertical step
/// is dropped (the wheel and a pad report one axis at a time, so this is the rare case), on any other node the vertical step counts.
pub(super) fn scroll_next(
    composed: &Composed,
    node: NodeId,
    steps: (i32, i32),
    now: &std::collections::BTreeMap<ElementId, usize>,
    now_x: &std::collections::BTreeMap<ElementId, u32>,
) -> Next {
    let (horizontal, vertical) = steps;
    let Some(scroll) = composed.scroll(node) else {
        return Next::Nothing;
    };
    if horizontal != 0 && scroll.last_x > 0 {
        // a table wider than its area: a sideways step moves it by the least a column may be
        let current = now_x
            .get(&scroll.place)
            .copied()
            .unwrap_or(0)
            .min(scroll.last_x);
        let step = horizontal
            .unsigned_abs()
            .saturating_mul(fs_object_grid_layout::MIN_PX);
        let moved = if horizontal > 0 {
            current.saturating_add(step).min(scroll.last_x)
        } else {
            current.saturating_sub(step)
        };
        return Next::ScrollX(scroll.place.clone(), moved);
    }
    let current = now
        .get(&scroll.place)
        .copied()
        .unwrap_or(0)
        .min(scroll.last_first);
    let step = usize::try_from(vertical.unsigned_abs()).unwrap_or(usize::MAX);
    let first = if vertical >= 0 {
        current.saturating_add(step).min(scroll.last_first)
    } else {
        current.saturating_sub(step)
    };
    Next::Scroll(scroll.place.clone(), first)
}

/// What a page key comes to over the list that scrolls (the first one in the order of the description): `page-down` and `page-up` move by
/// one page less one item (the last item stays in view), `home` goes to the first item, `end` to the last page. None for any other key or
/// when nothing scrolls.
pub(super) fn page_next(
    composed: &Composed,
    key: &str,
    now: &std::collections::BTreeMap<ElementId, usize>,
) -> Option<Next> {
    if !matches!(key, "page-down" | "page-up" | "home" | "end") {
        return None;
    }
    let scroll = composed.paging_target()?;
    let current = now
        .get(&scroll.place)
        .copied()
        .unwrap_or(0)
        .min(scroll.last_first);
    let step = scroll.page.saturating_sub(1).max(1);
    let first = match key {
        "page-down" => current.saturating_add(step).min(scroll.last_first),
        "page-up" => current.saturating_sub(step),
        "home" => 0,
        _ => scroll.last_first,
    };
    Some(Next::Scroll(scroll.place.clone(), first))
}
