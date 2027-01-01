//! Rows of the live editing of the engine contract: a change the engine reports (`Edited`) is taken when it is based on the revision and the
//! step the host expects and the field shows the new text; a stale change leaves the text as it was; a secret field never draws what is typed;
//! a moved cursor (`Selected`) is taken quietly.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fmt::Write as _;

mod compose_support;
mod windows_support;

use compose_support::{RECORDS, TASKS, task_form};
use fs_core_compositor::windows::CompositorLimits;
use fs_core_compositor_contract::Engine;
use fs_core_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine::{
    BlockName, ByteRange, Edited, Gesture, Node, RawInput, Revision, Selected, SlotValue,
    TextChange,
};
use windows_support::menu::{center, press};
use windows_support::{Fakes, fakes_described, frontend, person, read_text, request};

fn setup(field: &str, secret: bool) -> Fakes {
    let mut text = TASKS.to_owned();
    let a = text.find("[[action]]").unwrap();
    let b = text.find("[[message]]").unwrap();
    text.replace_range(a..b, "");
    let mark = if secret { "\nsecret = true" } else { "" };
    write!(
        text,
        "\n[[page.place]]\nelem = \"block:main/field\"\nat = \"field\"\nblock = \"form-field\"\nsource = 1\n\n[[page.place.bind]]\nelem = \"bind:field/1\"\nslot = \"value\"\nnth = 0\nfield = \"{field}\"\nrole = \"input\"{mark}\n"
    )
    .unwrap();
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&text))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![RECORDS.as_bytes().to_vec()],
        }],
    );
    fake
}

fn field(fake: &Fakes) -> Node {
    fn walk(node: &Node, out: &mut Vec<Node>) {
        out.push(node.clone());
        node.children.iter().for_each(|child| walk(child, out));
    }
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse("form-field").unwrap();
    all.into_iter()
        .find(|n| n.block == wanted)
        .expect("the field")
}

fn value(node: &Node) -> Option<String> {
    node.slots.iter().find_map(|slot| match &slot.value {
        SlotValue::Text(text) if slot.name.as_str() == "value" => Some(text.as_str().to_owned()),
        _ => None,
    })
}

fn edited(base: Revision, step: u32, at: usize, inserted: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::Edited(Edited {
            base,
            step,
            change: TextChange::new(ByteRange::at(at), inserted).unwrap(),
            cursor: at + inserted.len(),
            selection: None,
        }),
    }
}

/// A window with the field focused.
fn focused(
    fake: &Fakes,
) -> (
    fs_core_compositor::windows::StampedView<windows_support::TestPorts>,
    fs_core_compositor_contract::WindowRef,
) {
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (x, y) = center(&field(fake));
    view.input(window, press(x, y)).unwrap();
    (view, window)
}

#[test]
fn a_change_of_the_engine_is_taken_in_order_and_a_stale_one_is_not() {
    let fake = setup("title", false);
    let (view, window) = focused(&fake);
    let first = Revision::first();
    assert_eq!(value(&field(&fake)).as_deref(), Some("Buy bread"));
    view.input(window, edited(first, 0, 9, "!")).unwrap();
    assert_eq!(value(&field(&fake)).as_deref(), Some("Buy bread!"));
    view.input(window, edited(first, 1, 10, "?")).unwrap();
    assert_eq!(value(&field(&fake)).as_deref(), Some("Buy bread!?"));
    // a change based on another revision is dropped: the text stays
    view.input(window, edited(first.next(), 0, 0, "X")).unwrap();
    assert_eq!(value(&field(&fake)).as_deref(), Some("Buy bread!?"));
}

#[test]
fn a_moved_cursor_is_taken_quietly_and_a_secret_field_never_draws_the_typed_text() {
    let fake = setup("title", false);
    let (view, window) = focused(&fake);
    let selected = RawInput {
        position: None,
        gesture: Gesture::Selected(Selected::new(Revision::first(), 3, None)),
    };
    view.input(window, selected).unwrap();
    assert_eq!(value(&field(&fake)).as_deref(), Some("Buy bread"));
    let fake = setup("password", true);
    let (view, window) = focused(&fake);
    view.input(window, edited(Revision::first(), 0, 0, "hunter2"))
        .unwrap();
    assert_eq!(
        value(&field(&fake)),
        None,
        "no text of a secret in the scene"
    );
}

#[test]
fn a_change_with_a_control_or_format_character_is_refused_and_the_engine_is_told_the_text_again() {
    for bad in ["\u{7}", "\u{200b}", "\u{202e}"] {
        let fake = setup("title", false);
        let (view, window) = focused(&fake);
        view.input(window, edited(Revision::first(), 0, 9, bad))
            .unwrap();
        assert_eq!(
            value(&field(&fake)).as_deref(),
            Some("Buy bread"),
            "{bad:?} does not get into the text"
        );
        let sent = fake.engine.texts_set();
        assert_eq!(sent.len(), 1, "the engine is given the text again");
        assert_eq!(sent[0].2.text, "Buy bread");
    }
}

#[test]
fn a_change_past_the_most_characters_of_a_place_is_refused() {
    let fake = setup("title", false);
    let (view, window) = focused(&fake);
    let long = "a".repeat(1100);
    view.input(window, edited(Revision::first(), 0, 9, &long))
        .unwrap();
    assert_eq!(value(&field(&fake)).as_deref(), Some("Buy bread"));
    assert_eq!(fake.engine.texts_set().len(), 1);
}

#[test]
fn after_a_refusal_the_next_change_on_the_new_revision_is_taken() {
    let fake = setup("title", false);
    let (view, window) = focused(&fake);
    view.input(window, edited(Revision::first(), 0, 9, "\u{7}"))
        .unwrap();
    let revision = fake.engine.texts_set()[0].2.revision;
    view.input(window, edited(revision, 0, 9, "!")).unwrap();
    assert_eq!(value(&field(&fake)).as_deref(), Some("Buy bread!"));
}
