//! A field of a kind the host knows takes everything from the kind: the input hint, the refusal of the kind's own check (the word of the
//! problem, or its text from the shared texts) and the link of a valid text. A field with no kind, or of a kind the host does not know,
//! stays plain text.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use std::fmt::Write;

use compose_support::{BLOCKS, Case, TASKS};
use fs_core_compositor::compose::{FieldKind, FieldKinds, compose};
use fs_core_compositor::description::{ElementId, KnownBlocks, Name, ReadLimits, read_description};
use fs_core_engine::{Node, SlotValue};

fn check(text: &str) -> Result<String, String> {
    if text.contains('@') {
        Ok(text.to_owned())
    } else {
        Err("MissingAt".to_owned())
    }
}

fn link(text: &str) -> Option<String> {
    text.contains('.').then(|| format!("mailto:{text}"))
}

fn kinds() -> FieldKinds {
    FieldKinds::new().with(
        Name::parse("email-address").unwrap(),
        FieldKind {
            input_hint: "email".to_owned(),
            check,
            link: Some(link),
        },
    )
}

/// The tasks page with a text field bound to the title, of the kind `kind` (none: no kind).
fn case(kind: Option<&str>) -> Case {
    let mut text = TASKS.to_owned();
    let a = text.find("[[action]]").unwrap();
    let b = text.find("[[message]]").unwrap();
    text.replace_range(a..b, "");
    let kind_line = kind.map_or(String::new(), |kind| format!("kind = \"{kind}\"\n"));
    write!(
        text,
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
{kind_line}"#
    )
    .unwrap();
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    let mut case = Case::tasks();
    case.description = read_description(&text, &known, ReadLimits::default()).unwrap();
    case.settings = case.settings.with_field_kinds(kinds());
    case
}

fn field(case: &Case) -> Node {
    let composed = compose(&case.input()).unwrap();
    let mut all = vec![composed.scene().root.clone()];
    let mut found = None;
    while let Some(node) = all.pop() {
        if node.block.as_str() == "form-field" {
            found = Some(node.clone());
        }
        all.extend(node.children.clone());
    }
    found.expect("the field is in the scene")
}

fn text_of(node: &Node, name: &str) -> Option<String> {
    node.slots.iter().find_map(|slot| match &slot.value {
        SlotValue::Text(text) if slot.name.as_str() == name => Some(text.as_str().to_owned()),
        _ => None,
    })
}

#[test]
fn a_field_of_a_known_kind_carries_the_input_hint_and_the_problem_of_the_check() {
    let node = field(&case(Some("email-address")));
    assert_eq!(text_of(&node, "input-hint").as_deref(), Some("email"));
    assert_eq!(
        text_of(&node, "problem").as_deref(),
        Some("MissingAt"),
        "`Buy bread` is no address: the word of the problem stands where no text is known"
    );
    assert_eq!(text_of(&node, "link"), None, "an invalid text has no link");
}

#[test]
fn a_valid_text_has_the_link_of_the_kind_and_no_problem() {
    let mut case = case(Some("email-address"));
    case.menu.typed.insert(
        ElementId::parse("block:main/field").unwrap(),
        "ada@example.org".to_owned(),
    );
    let node = field(&case);
    assert_eq!(text_of(&node, "problem"), None);
    assert_eq!(
        text_of(&node, "link").as_deref(),
        Some("mailto:ada@example.org")
    );
}

#[test]
fn a_field_with_no_kind_or_an_unknown_kind_stays_plain_text() {
    for kind in [None, Some("fax-number")] {
        let node = field(&case(kind));
        assert_eq!(text_of(&node, "input-hint"), None);
        assert_eq!(text_of(&node, "problem"), None);
        assert_eq!(text_of(&node, "link"), None);
    }
}
