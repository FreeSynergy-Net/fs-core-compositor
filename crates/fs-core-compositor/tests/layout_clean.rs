//! Tests: the inputs that are not sizes are cleaned the same way everywhere (card c1, c2 of the rows of 28.12.).
//!
//! Pattern: none; tests.
//!
//! Written with AI help (Claude Sonnet 5.5).
#![allow(clippy::pedantic)]

mod layout_support;

use fs_core_compositor::layout::fit::{Fit, Len};
use fs_core_compositor::layout::flow::{heights, lines};
use layout_support::{it, o};

fn fit(h: f32) -> Fit {
    Fit {
        min: 1.0,
        width: 1.0,
        max: 1.0,
        grow: 1.0,
        min_h: h,
        height: h,
        fill: true,
        reflow_2d: false,
    }
}

#[test]
fn an_em_that_is_not_a_size_resolves_nothing() {
    assert_eq!(Len::Em(2.0).resolve(16.0), Some(32.0));
    assert_eq!(Len::Em(-2.0).resolve(-16.0), None);
    assert_eq!(Len::Em(2.0).resolve(-16.0), None);
    assert_eq!(Len::Em(2.0).resolve(f32::NAN), None);
    assert_eq!(Len::Em(2.0).resolve(f32::INFINITY), None);
    assert_eq!(Len::Lpx(5.0).resolve(f32::NAN), Some(5.0));
}

#[test]
fn a_height_that_is_not_a_size_counts_as_zero() {
    let a = it(100.0, 100.0, 100.0, 1.0);
    let ls = lines(250.0, &[a, a, a], &o(0.0));
    let fits = [fit(50.0), fit(80.0), fit(40.0)];
    let zero = heights(0.0, &ls, &fits);
    assert_eq!(heights(f32::NAN, &ls, &fits), zero);
    assert_eq!(heights(f32::INFINITY, &ls, &fits), zero);
    assert_eq!(heights(-5.0, &ls, &fits), zero);
}
