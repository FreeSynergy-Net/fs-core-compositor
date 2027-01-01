//! Rows of a text field over records: it shows the selected record and forgets what was typed when the selection moves, a secret field
//! stays masked while typed into, and typed text drops bidi and zero-width characters.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports (the records come through the sources port).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod windows_support;

use compose_support::{RECORDS, TASKS, task_form};
use fs_core_compositor::windows::CompositorLimits;
use fs_core_compositor_contract::Engine;
use fs_core_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine::{BlockName, Gesture, Node, RawInput};
use windows_support::menu::{center, press};
use windows_support::{Fakes, fakes_described, frontend, person, read_text, request};

fn nodes_of(fake: &Fakes, block: &str) -> Vec<Node> {
    fn walk(node: &Node, out: &mut Vec<Node>) {
        out.push(node.clone());
        node.children.iter().for_each(|child| walk(child, out));
    }
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse(block).unwrap();
    all.into_iter().filter(|n| n.block == wanted).collect()
}

/// The tasks list (no action) with a text field bound to the title of the record.
fn with_field() -> String {
    let mut text = TASKS.to_owned();
    let a = text.find("[[action]]").unwrap();
    let b = text.find("[[message]]").unwrap();
    text.replace_range(a..b, "");
    text.push_str(
        r#"
[[page.place]]
elem = "block:main/field"
at = "field"
block = "form-field"
source = 1

[[page.place.bind]]
elem = "bind:field/1"
slot = "value"
nth = 0
field = "title"
role = "input"
"#,
    );
    text
}

fn field_value(fake: &Fakes) -> Option<String> {
    nodes_of(fake, "form-field").first().and_then(|node| {
        node.slots.iter().find_map(|slot| match &slot.value {
            fs_core_engine::SlotValue::Text(text) if slot.name.as_str() == "value" => {
                Some(text.as_str().to_owned())
            }
            _ => None,
        })
    })
}

#[test]
fn a_text_field_shows_the_selected_record_and_forgets_what_was_typed_when_the_selection_moves() {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&with_field()))],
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
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert_eq!(field_value(&fake).as_deref(), Some("Buy bread"));
    let (ix, iy) = center(&nodes_of(&fake, "item")[1]);
    view.input(window, press(ix, iy)).unwrap();
    assert_eq!(
        field_value(&fake).as_deref(),
        Some("Call Ben"),
        "the field follows the selected record"
    );
    let (fx, fy) = center(&nodes_of(&fake, "form-field")[0]);
    view.input(window, press(fx, fy)).unwrap();
    view.input(
        window,
        RawInput {
            position: None,
            gesture: Gesture::TextInput(fs_core_engine::DisplayText::new("!").unwrap()),
        },
    )
    .unwrap();
    assert_eq!(field_value(&fake).as_deref(), Some("Call Ben!"));
    let (ix, iy) = center(&nodes_of(&fake, "item")[0]);
    view.input(window, press(ix, iy)).unwrap();
    assert_eq!(
        field_value(&fake).as_deref(),
        Some("Buy bread"),
        "typed text is gone with the selection that it belonged to"
    );
}

#[test]
fn typing_into_a_secret_field_never_draws_the_text() {
    let described = with_field().replace("field = \"title\"", "field = \"token\"");
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&described))],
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
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (fx, fy) = center(&nodes_of(&fake, "form-field")[0]);
    view.input(window, press(fx, fy)).unwrap();
    view.input(
        window,
        RawInput {
            position: None,
            gesture: Gesture::TextInput(fs_core_engine::DisplayText::new("hunter2").unwrap()),
        },
    )
    .unwrap();
    assert_eq!(
        field_value(&fake),
        None,
        "a secret field has no text value in the scene"
    );
    let field = &nodes_of(&fake, "form-field")[0];
    assert!(
        field
            .slots
            .iter()
            .any(|slot| slot.name.as_str() == "value"
                && slot.value == fs_core_engine::SlotValue::Masked),
        "the field stays masked"
    );
}

#[test]
fn bidi_and_zero_width_characters_are_not_typed() {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&with_field()))],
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
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (fx, fy) = center(&nodes_of(&fake, "form-field")[0]);
    view.input(window, press(fx, fy)).unwrap();
    view.input(
        window,
        RawInput {
            position: None,
            gesture: Gesture::TextInput(
                fs_core_engine::DisplayText::new("a\u{202e}b\u{200b}c").unwrap(),
            ),
        },
    )
    .unwrap();
    assert_eq!(field_value(&fake).as_deref(), Some("Buy breadabc"));
}

#[test]
fn typing_into_an_empty_field_the_description_marks_secret_never_draws_the_text() {
    // no record shows the field (the title of the records is not the bound field): only the mark of the description says it is secret
    let described = with_field()
        .replace("field = \"title\"", "field = \"password\"")
        .replace("role = \"input\"", "role = \"input\"\nsecret = true");
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&described))],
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
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (fx, fy) = center(&nodes_of(&fake, "form-field")[0]);
    view.input(window, press(fx, fy)).unwrap();
    view.input(
        window,
        RawInput {
            position: None,
            gesture: Gesture::TextInput(fs_core_engine::DisplayText::new("hunter2").unwrap()),
        },
    )
    .unwrap();
    assert_eq!(field_value(&fake), None, "no text value in the scene");
    assert!(
        nodes_of(&fake, "form-field")[0]
            .slots
            .iter()
            .any(|slot| slot.name.as_str() == "value"
                && slot.value == fs_core_engine::SlotValue::Masked),
        "the typed secret is drawn masked"
    );
}

#[test]
fn a_form_row_carries_its_label_words() {
    let described = with_field().replace(
        "source = 1\n\n[[page.place.bind]]\nelem = \"bind:field/1\"",
        "source = 1\ntitle = \"tasks-heading\"\n\n[[page.place.bind]]\nelem = \"bind:field/1\"",
    );
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&described))],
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
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    view.open(request(&anna)).unwrap();
    let field = &nodes_of(&fake, "form-field")[0];
    let label = field.slots.iter().find_map(|slot| match &slot.value {
        fs_core_engine::SlotValue::Text(text) if slot.name.as_str() == "label" => {
            Some(text.as_str().to_owned())
        }
        _ => None,
    });
    assert_eq!(label.as_deref(), Some("My tasks"));
    let has_title = field.slots.iter().any(|slot| slot.name.as_str() == "title");
    assert!(
        !has_title,
        "a form row has the ONE slot `label`, never `title`"
    );
}
