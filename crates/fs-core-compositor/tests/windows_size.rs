//! Rows of the size of a window: a resize draws the window again at the new size (the scene root has it), the same size draws nothing,
//! a size above the ceiling of the table is refused, and a window of another person is unknown.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_core_compositor::windows::CompositorLimits;
use fs_core_compositor_contract::{
    Engine, EngineCode, RENDER_SIZE_CODE_CEILING, Size, SizeCeiling,
};
use windows_support::{Fakes, fakes, person, request};

fn root_size(fake: &Fakes) -> (u32, u32) {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    (scene.root.geometry.width(), scene.root.geometry.height())
}

#[test]
fn a_resize_draws_the_window_again_at_the_new_size() {
    let fake = fakes();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let ceiling = CompositorLimits::standard().ceiling();
    let drawn = fake.engine.drawn().len();
    let before = root_size(&fake);
    let bigger = Size::new(before.0 + 100, before.1 + 50, ceiling).unwrap();
    view.resize(window, bigger).unwrap();
    let after_size = root_size(&fake);
    assert_eq!(after_size.0, before.0 + 100);
    assert!(
        after_size.1 > before.1,
        "the window grew: {before:?} -> {after_size:?}"
    );
    let after = fake.engine.drawn().len();
    assert!(after > drawn, "the window was drawn again");
    view.resize(window, bigger).unwrap();
    assert_eq!(
        fake.engine.drawn().len(),
        after,
        "the same size draws nothing"
    );
}

#[test]
fn a_size_above_the_ceiling_is_refused_and_another_persons_window_is_unknown() {
    let fake = fakes();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let ceiling = CompositorLimits::standard().ceiling();
    let side = ceiling.side() + 1;
    let code_ceiling = SizeCeiling::new(RENDER_SIZE_CODE_CEILING).unwrap();
    let too_big = Size::new(side, side, code_ceiling).unwrap();
    assert_eq!(
        windows_support::code(view.resize(window, too_big)),
        EngineCode::SizeTooLarge
    );
    let ben = fake.compositor.as_subject(person(2));
    let fine = Size::new(200, 100, ceiling).unwrap();
    assert_eq!(
        windows_support::code(ben.resize(window, fine)),
        EngineCode::WindowUnknown
    );
}
