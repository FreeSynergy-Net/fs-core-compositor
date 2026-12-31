//! Rows of typed text: a focused typing place keeps what is typed (appended, backspace deletes the last character), shows it as the value
//! of its node, and a button press hands every typed field over as a parameter named like the field.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_core_compositor::windows::{ActionParam, InputOutcome, ParamValue};
use fs_core_compositor_contract::Engine;
use fs_core_engine::{BlockName, Gesture, Node, RawInput, SlotName, SlotValue};
use windows_support::menu::{center, key, press, walk};
use windows_support::{Fakes, fakes_described, frontend, person, read_text, request};

const FORM: &str = r#"
schema = 4
kind = "frontend"
id = "people-form"
extends = "net.freesynergy.Tasks"
title = "form-title"

[[source]]
elem = "source:1"
n = 1
contract = "tasks@>=0.0.1, <0.2.0"
type = "Task"
scope = "all"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/name"
at = "name"
block = "form-field"

[[page.place.bind]]
elem = "bind:name/1"
slot = "value"
nth = 0
field = "title"
role = "input"

[[page.place]]
elem = "block:main/save"
at = "save"
block = "text"
text = "form-title"

[[action]]
elem = "action:save"
at = "block:main/save"
trigger = "button"
source = 1
command = "tasks.save"

[[message]]
elem = "message:title"
key = "form-title"
lang = "en"
text = "Form"
"#;

fn setup() -> Fakes {
    fakes_described(
        fs_core_compositor::windows::CompositorLimits::standard(),
        vec![(frontend(), read_text(FORM))],
    )
}

fn nodes(fake: &Fakes, block: &str) -> Vec<Node> {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse(block).unwrap();
    all.into_iter()
        .filter(|n| n.block == wanted)
        .cloned()
        .collect()
}

fn value_of(node: &Node) -> Option<String> {
    let wanted = SlotName::parse("value").unwrap();
    node.slots.iter().find_map(|slot| match &slot.value {
        SlotValue::Text(text) if slot.name == wanted => Some(text.as_str().to_owned()),
        _ => None,
    })
}

fn typed(word: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::TextInput(fs_core_engine::DisplayText::new(word).unwrap()),
    }
}

#[test]
fn typed_text_is_kept_shown_and_handed_over_by_a_button_press() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let field = nodes(&fake, "form-field").remove(0);
    let (x, y) = center(&field);
    view.input(window, press(x, y)).unwrap();
    for word in ["ab", "c"] {
        view.input(window, typed(word)).unwrap();
    }
    view.input(window, key("backspace")).unwrap();
    assert_eq!(
        value_of(&nodes(&fake, "form-field")[0]).as_deref(),
        Some("ab"),
        "the field shows what was typed, minus the deleted character"
    );
    let save = nodes(&fake, "text").pop().expect("the button place");
    let (x, y) = center(&save);
    let outcome = view.input(window, press(x, y)).unwrap();
    let InputOutcome::HandedOff(handed) = outcome else {
        panic!("a hand-off was expected, got {outcome:?}");
    };
    assert_eq!(handed.word().as_str(), "tasks.save");
    let params: Vec<(String, ParamValue)> = handed
        .params
        .iter()
        .map(|ActionParam { name, value }| (name.as_str().to_owned(), value.clone()))
        .collect();
    assert_eq!(
        params,
        [("title".to_owned(), ParamValue::Text("ab".to_owned()))]
    );
}

#[test]
fn nothing_typed_hands_over_no_parameter() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let save = nodes(&fake, "text").pop().expect("the button place");
    let (x, y) = center(&save);
    let InputOutcome::HandedOff(handed) = view.input(window, press(x, y)).unwrap() else {
        panic!("a hand-off was expected");
    };
    assert!(
        handed.params.is_empty(),
        "no field shows a value and nothing was typed"
    );
}

#[test]
fn a_button_with_the_condition_selected_hands_off_nothing_while_no_record_is_selected() {
    let described = FORM.replace(
        "command = \"tasks.save\"",
        "command = \"tasks.save\"\non = \"selected\"",
    );
    let fake = fakes_described(
        fs_core_compositor::windows::CompositorLimits::standard(),
        vec![(frontend(), read_text(&described))],
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let save = nodes(&fake, "text").pop().expect("the button place");
    let (x, y) = center(&save);
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored,
        "Save changes the selected record: with none selected there is nothing to hand off"
    );
}
