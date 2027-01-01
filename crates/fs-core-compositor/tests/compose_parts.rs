//! The outline mode: a block that declares parts in the component catalog carries the slot `parts` only when the setting `inspect-parts` is
//! on AND a person's starter acts (never an AI seat); the effect text comes from the shared texts (else its key) and never holds a value of
//! a field; a block with more parts than the bound is cut and the compose says so in a note, not in the problem slot of a node.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use std::fmt::Write;

use compose_support::{BLOCKS, Case, TASKS};
use fs_core_compositor::compose::{NoteCode, SharedTexts, compose};
use fs_core_compositor::description::{KnownBlocks, Name, ReadLimits, read_description};
use fs_core_compositor_component::Catalog;
use fs_core_engine::{Node, SlotValue};

/// The tasks page with a form field bound to the title (its value is `Buy bread`), plus a program message that tries to word a part.
fn case() -> Case {
    let mut text = TASKS.to_owned();
    let a = text.find("[[action]]").unwrap();
    let b = text.find("[[message]]").unwrap();
    text.replace_range(a..b, "");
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

[[message]]
elem = "message:part-label"
key = "part-form-field-label"
lang = "en"
text = "PROGRAM WORDS Buy bread"
"#
    )
    .unwrap();
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    let mut case = Case::tasks();
    case.description = read_description(&text, &known, ReadLimits::default()).unwrap();
    case
}

fn on(case: &mut Case, catalog: &Catalog) {
    let shared = SharedTexts::new()
        .with(
            Name::parse("part-form-field-label").unwrap(),
            Name::parse("en").unwrap(),
            "The name of the field",
        )
        .with(
            Name::parse("part-form-field-input").unwrap(),
            Name::parse("en").unwrap(),
            "Where the text is typed",
        );
    case.settings = case
        .settings
        .clone()
        .with_block_parts(catalog)
        .with_shared_texts(shared)
        .with_inspect_parts(true);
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

fn parts(node: &Node) -> Option<Vec<fs_core_engine::PartOutline>> {
    node.slots.iter().find_map(|slot| match &slot.value {
        SlotValue::Parts(entries) => Some(entries.clone()),
        _ => None,
    })
}

#[test]
fn the_setting_is_off_by_default_and_no_slot_is_given() {
    let mut case = case();
    case.settings = case
        .settings
        .clone()
        .with_block_parts(&Catalog::first_light());
    assert_eq!(parts(&field(&case)), None);
}

#[test]
fn a_starter_with_the_setting_on_gets_the_parts_inside_the_node_with_the_shared_words() {
    let mut case = case();
    on(&mut case, &Catalog::first_light());
    let node = field(&case);
    let entries = parts(&node).expect("the slot is given");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].name.as_str(), "label");
    assert_eq!(entries[0].effect.as_str(), "The name of the field");
    assert_eq!(entries[1].effect.as_str(), "Where the text is typed");
    for entry in &entries {
        let rect = entry.rect;
        assert!(rect.x() >= 0 && rect.y() >= 0, "the origin is the node's");
        assert!(rect.x() as u32 + rect.width() <= node.geometry.width());
        assert!(rect.y() as u32 + rect.height() <= node.geometry.height());
    }
}

#[test]
fn an_ai_seat_never_gets_the_slot_even_with_the_setting_on() {
    let mut case = case();
    on(&mut case, &Catalog::first_light());
    case.ai = true;
    assert_eq!(parts(&field(&case)), None);
}

#[test]
fn no_value_of_a_field_and_no_word_of_the_program_enters_an_effect_text() {
    let mut case = case();
    on(&mut case, &Catalog::first_light());
    case.menu.typed.insert(
        fs_core_compositor::description::ElementId::parse("block:main/field").unwrap(),
        "SECRET-TYPED".to_owned(),
    );
    for entry in parts(&field(&case)).unwrap() {
        let effect = entry.effect.as_str();
        assert!(!effect.contains("Buy bread") && !effect.contains("SECRET-TYPED"));
        assert!(
            !effect.contains("PROGRAM WORDS"),
            "only the shared pack words a part"
        );
    }
}

#[test]
fn a_missing_shared_text_shows_its_key_never_blank() {
    let mut case = case();
    on(&mut case, &Catalog::first_light());
    case.settings = case.settings.clone().with_shared_texts(SharedTexts::new());
    let entries = parts(&field(&case)).unwrap();
    assert_eq!(entries[0].effect.as_str(), "part-form-field-label");
}

#[test]
fn a_block_with_more_parts_than_the_bound_is_cut_and_the_compose_notes_it() {
    let mut toml = String::from("[block.form-field]\nparts = [\"root\"]\n");
    for n in 0..70 {
        write!(
            toml,
            "[[block.form-field.part]]\nname = \"part-{n}\"\nat = [0, 0, 100, 100]\neffect = \"part-effect\"\n"
        )
        .unwrap();
    }
    let catalog = Catalog::read(&toml).unwrap();
    let mut case = case();
    on(&mut case, &catalog);
    assert_eq!(parts(&field(&case)).unwrap().len(), 64);
    let composed = compose(&case.input()).unwrap();
    let note = composed
        .notes()
        .iter()
        .find(|note| note.code() == NoteCode::PartsCut)
        .expect("the cut is noted");
    assert_eq!(note.setting(), Some("inspect-parts"));
    assert!(
        !field(&case)
            .slots
            .iter()
            .any(|slot| slot.name.as_str() == "problem"),
        "the cut never goes into the problem slot"
    );
}
