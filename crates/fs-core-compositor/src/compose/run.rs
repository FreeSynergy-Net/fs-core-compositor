//! The function [`compose`] and its input: a page of a description, the forms read for the window, the facts of the window.
//!
//! Pattern: Pure function (all input is explicit; no port, no clock, no state).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{BTreeSet, HashMap};

use fs_core_compositor_contract::{Size, WindowData};
use fs_core_compositor_sources::FormData;
use fs_core_engine::{BlockName, EngineCapabilities, Scene};
use fs_core_value::Reference;

use super::build::Build;
use super::face::{ProgramIdentity, layer};
use super::layout::Rect;
use super::live::LiveTexts;
use super::records::{Record, read_records};
use super::refusal::{ComposeCode, ComposeRefusal, refuse};
use super::routes::{Composed, Indexes};
use super::settings::ComposeSettings;
use crate::description::{Description, Source, Word};
use crate::windows::ActorKind;

/// The block names the engine can draw, answered once by its capabilities.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockSupport(BTreeSet<BlockName>);

impl BlockSupport {
    /// The blocks listed in the capabilities of an engine.
    #[must_use]
    pub fn from_capabilities(capabilities: &EngineCapabilities) -> Self {
        Self(capabilities.blocks.iter().cloned().collect())
    }

    /// Whether the engine can draw `block`.
    #[must_use]
    pub fn contains(&self, block: &BlockName) -> bool {
        self.0.contains(block)
    }
}

/// Everything compose needs, explicit.
pub struct ComposeInput<'a> {
    /// The description of the frontend.
    pub description: &'a Description,
    /// The index of the page to show.
    pub page: usize,
    /// The forms read for this window through the sources port (`read_forms`).
    pub forms: &'a [FormData],
    /// What the live views show now (read once per draw by the caller).
    pub views: &'a LiveTexts,
    /// What the engine can draw.
    pub supported: &'a BlockSupport,
    /// The size of the window.
    pub size: Size,
    /// Real or sample data (a sample window is marked in the trusted frame).
    pub data: WindowData,
    /// The identity of the program shown in the frame.
    pub face: &'a ProgramIdentity,
    /// Who acts in the window (an AI actor always shows the AI mark).
    pub actor: ActorKind,
    /// The settings of compose.
    pub settings: &'a ComposeSettings,
    /// The window-local state of the menu (what is selected).
    pub menu: &'a super::menu::MenuState,
}

/// The form a source reads: `urn:fs:form:` and the lower-case data type of the source (the bind part replaces this by the declared
/// form of the module). `None` when the data type does not make a reference.
#[must_use]
pub fn source_form(source: &Source) -> Option<Reference> {
    let kind = source.data_type.as_str().to_ascii_lowercase();
    Reference::parse(&format!("urn:fs:form:{kind}")).ok()
}

/// Composes one page into a scene plus the private routes.
///
/// # Errors
/// `page-unknown`, `trusted-block-name`, `block-unsupported`, `records-bad`, `size-bad`, `text-bad` and `scene-bad` (see [`ComposeCode`]).
pub fn compose(input: &ComposeInput<'_>) -> Result<Composed, ComposeRefusal> {
    let settings = input.settings;
    let page = input
        .description
        .pages
        .get(input.page)
        .ok_or_else(|| refuse(ComposeCode::PageUnknown, "page", &input.page.to_string()))?;
    let read = read_records(input.forms, settings.records)?;
    let (by_source, labels) = per_source(input, &read);
    let shortcuts = super::keys::shortcut_table(input.description, settings)?;
    let (width, height) = (input.size.width(), input.size.height());
    if height <= settings.frame_height {
        return Err(refuse(ComposeCode::SizeBad, "what", "frame"));
    }
    let bar = Rect {
        x: 0,
        y: 0,
        width,
        height: settings.frame_height,
    };
    let area = Rect {
        x: 0,
        y: i32::try_from(bar.height).unwrap_or(i32::MAX),
        width,
        height: height - bar.height,
    };
    let trusted = layer(input.face, input.data, input.actor, bar, settings)?;
    let mut build = Build {
        description: input.description,
        supported: input.supported,
        settings,
        records: &by_source,
        partial: read.partial,
        labels: &labels,
        current: None,
        views: input.views,
        menu: input.menu,
        next: 0,
        routes: HashMap::new(),
        openers: HashMap::new(),
        menu_nodes: std::collections::HashSet::new(),
        focusables: HashMap::new(),
        focus_order: Vec::new(),
        inputs: Vec::new(),
        items: HashMap::new(),
        scrolls: HashMap::new(),
        heads: HashMap::new(),
        head_lines: Vec::new(),
        dividers: Vec::new(),
        tables: HashMap::new(),
        notes: Vec::new(),
        inspect: settings.inspect_parts && input.actor == ActorKind::Starter,
        parts_total: 0,
    };
    let root = build.page_with_head_menu(page.frame.word(), page.navigation, &page.places, area)?;
    let scene = Scene::new(settings.look.clone(), root, trusted);
    scene.check().map_err(|refusal| {
        refuse(
            ComposeCode::SceneBad,
            "code",
            &fs_core_code::message_key(refusal.code()),
        )
    })?;
    Ok(Composed::new(
        scene,
        Indexes {
            routes: build.routes,
            openers: build.openers,
            menu_nodes: build.menu_nodes,
            shortcuts,
            focusables: build.focusables,
            focus_order: build.focus_order,
            inputs: build.inputs,
            items: build.items,
            scrolls: build.scrolls,
            heads: build.heads,
            head_lines: build.head_lines,
            dividers: build.dividers,
            tables: build.tables,
            notes: build.notes,
        },
    ))
}

/// The records and the field labels of each source of the description, in the order of the sources (a source whose form was not read has none).
fn per_source(
    input: &ComposeInput<'_>,
    read: &super::records::Read,
) -> (
    Vec<Vec<Record>>,
    Vec<std::collections::BTreeMap<String, String>>,
) {
    let by_source: Vec<Vec<Record>> = input
        .description
        .sources
        .iter()
        .map(|source| {
            let form = source_form(source);
            read.forms
                .iter()
                .find(|(name, _)| Some(name) == form.as_ref())
                .map(|(_, records)| records.clone())
                .unwrap_or_default()
        })
        .collect();
    let labels: Vec<std::collections::BTreeMap<String, String>> = input
        .description
        .sources
        .iter()
        .map(|source| {
            let form = source_form(source);
            read.labels
                .iter()
                .find(|(name, _)| Some(name) == form.as_ref())
                .map(|(_, labels)| labels.clone())
                .unwrap_or_default()
        })
        .collect();
    (by_source, labels)
}
