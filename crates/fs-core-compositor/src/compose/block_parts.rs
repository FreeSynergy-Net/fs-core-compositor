//! The parts of a block for the outline mode (a developer and designer view): the block's OWN declaration in the component catalog
//! (a program repo never lists parts) turned into the node slot `parts` of the engine. The slot is given only when the setting
//! `inspect-parts` is on (default off) AND the actor is a person's starter: an AI seat never gets it, whatever the setting says.
//!
//! The effect text of a part is a text object of the shared texts (else its key); no value of any field can enter it, because nothing but
//! the shared pack is read for it. The compositor cuts at the bounds of the engine (64 per node, 1024 per scene) BEFORE the scene and says
//! so in a compose note (`parts-cut`), never in the `problem` slot of a node. A rectangle is given in thousandths of the node box and turned
//! into whole pixels here, clamped to the node.
//!
//! Pattern: Value object (declared outlines by block name) with a pure builder of the slot value.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use fs_core_compositor_component::Catalog;
use fs_core_engine::{
    BlockName, DisplayText, Geometry, PARTS_PER_NODE_MAX, PARTS_PER_SCENE_MAX, PartOutline,
    SlotValue,
};

use super::settings::ComposeSettings;
use crate::description::Name;

/// One declared part: the name, the rectangle in thousandths (x, y, width, height) and the key of its effect text.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Declared {
    name: BlockName,
    at: [u32; 4],
    effect: Name,
}

/// The declared parts by block name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct BlockParts {
    by_block: BTreeMap<BlockName, Vec<Declared>>,
}

/// The whole box in thousandths.
const WHOLE: u32 = 1000;

impl BlockParts {
    /// The parts the catalog declares; a declaration that does not fit (a bad name, a rectangle outside the box, an empty one) is left out.
    pub(crate) fn from_catalog(catalog: &Catalog) -> Self {
        let mut by_block = BTreeMap::new();
        for name in catalog.names() {
            let Some(block) = catalog.get(name) else {
                continue;
            };
            let Ok(key) = BlockName::parse(name.as_str()) else {
                continue;
            };
            let declared: Vec<Declared> = block
                .outlines
                .iter()
                .filter_map(|part| {
                    let [x, y, width, height] = part.at;
                    let fits = width > 0
                        && height > 0
                        && x.checked_add(width).is_some_and(|end| end <= WHOLE)
                        && y.checked_add(height).is_some_and(|end| end <= WHOLE);
                    fits.then_some(Declared {
                        name: BlockName::parse(&part.name).ok()?,
                        at: part.at,
                        effect: Name::parse(&part.effect)?,
                    })
                })
                .collect();
            if !declared.is_empty() {
                by_block.insert(key, declared);
            }
        }
        Self { by_block }
    }

    /// The slot value of a block node of the box `node`, at most `room` entries (the room left in the scene); the number of entries
    /// that were cut is the second value. `None` when the block declares no part.
    pub(crate) fn slot_value(
        &self,
        block: &BlockName,
        node: Geometry,
        room: usize,
        effect_text: impl Fn(&Name) -> String,
    ) -> Option<(SlotValue, usize, usize)> {
        let declared = self.by_block.get(block)?;
        let allowed = room.min(PARTS_PER_NODE_MAX);
        let mut entries = Vec::new();
        for part in declared.iter().take(allowed) {
            let [x, y, width, height] = part.at;
            let scale = |thousandths: u32, whole: u32| -> u32 {
                u32::try_from(u64::from(thousandths) * u64::from(whole) / u64::from(WHOLE))
                    .unwrap_or(whole)
            };
            let (left, top) = (scale(x, node.width()), scale(y, node.height()));
            let right = scale(x + width, node.width()).min(node.width());
            let bottom = scale(y + height, node.height()).min(node.height());
            let (Some(w), Some(h)) = (right.checked_sub(left), bottom.checked_sub(top)) else {
                continue;
            };
            let rect = Geometry::new(
                i32::try_from(left).unwrap_or(0),
                i32::try_from(top).unwrap_or(0),
                w.max(1),
                h.max(1),
            );
            let (Ok(rect), Ok(effect)) = (rect, DisplayText::new(&effect_text(&part.effect)))
            else {
                continue;
            };
            entries.push(PartOutline {
                name: part.name.clone(),
                rect,
                effect,
            });
        }
        let cut = declared.len().saturating_sub(entries.len());
        let count = entries.len();
        Some((SlotValue::Parts(entries), count, cut))
    }
}

/// The most entries a scene may carry (the bound of the engine).
pub(crate) const SCENE_MOST: usize = PARTS_PER_SCENE_MAX;

impl ComposeSettings {
    /// With the parts the block catalog declares for the outline mode. Default: none.
    #[must_use]
    pub fn with_block_parts(mut self, catalog: &Catalog) -> Self {
        self.block_parts = BlockParts::from_catalog(catalog);
        self
    }

    /// With the setting `inspect-parts`: the nodes of a block that declares parts carry the slot `parts` for a person's starter (never for
    /// an AI seat). Default: off.
    #[must_use]
    pub fn with_inspect_parts(mut self, on: bool) -> Self {
        self.inspect_parts = on;
        self
    }
}

impl super::build::Build<'_> {
    /// The node with the slot `parts` when the outline mode is on and the block `used` declares parts; the cut at the bounds of the engine
    /// raises the note `parts-cut` once for the place.
    pub(super) fn with_parts(
        &mut self,
        node: fs_core_engine::Node,
        used: &BlockName,
    ) -> Result<fs_core_engine::Node, super::refusal::ComposeRefusal> {
        if !self.inspect {
            return Ok(node);
        }
        let room = SCENE_MOST.saturating_sub(self.parts_total);
        let settings = self.settings;
        let found = settings
            .block_parts
            .slot_value(used, node.geometry, room, |key| {
                // The shared pack only (never a message of the program: no value of any field can get in), else the key itself.
                settings
                    .shared_texts
                    .lookup(key, &settings.language)
                    .unwrap_or_else(|| key.as_str())
                    .to_owned()
            });
        let Some((value, count, cut)) = found else {
            return Ok(node);
        };
        self.parts_total += count;
        if cut > 0 {
            if let Some((element, _)) = self.current.clone() {
                let note = super::note::ComposeNote::new(super::note::NoteCode::PartsCut, element)
                    .with_setting("inspect-parts");
                if !self.notes.contains(&note) {
                    self.notes.push(note);
                }
            }
        }
        Ok(node.with_slot(super::build::slot("parts")?, value))
    }
}
