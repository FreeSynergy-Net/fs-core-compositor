//! The settings of compose as data: language, look, the label of the sample mark, the height of the frame and of an item, the
//! bound on records per source. Defaults are data a profile may change; nothing here is a fact of the code.
//!
//! Pattern: Value object with checked builders (clamped, never above a code ceiling).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use fs_core_engine::{
    BlockName, DisplayText, LookName, MENU_BAR, MENU_ENTRY, STATUS_LINE, SlotName,
};
use fs_object_shortcut::{Platform, Shortcut};

use super::settings_caps::{FACTS_DEFAULT, FIELDS_DEFAULT, ITEMS_DEFAULT};
use super::shared_texts::SharedTexts;
use crate::description::Name;

/// The ceiling of records one source may show in the code.
pub const RECORDS_CODE_CEILING: usize = 4096;

/// The settings of compose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposeSettings {
    pub(crate) language: Name,
    pub(crate) look: LookName,
    pub(crate) sample_label: DisplayText,
    pub(crate) item_block: BlockName,
    pub(crate) item_blocks: BTreeMap<BlockName, BlockName>,
    pub(crate) tile_size: (u32, u32),
    pub(crate) max_fields: usize,
    pub(crate) max_items: usize,
    pub(crate) max_facts: usize,
    pub(crate) frame_height: u32,
    pub(crate) item_height: u32,
    pub(crate) menu_height: u32,
    pub(crate) menu_entry_width: u32,
    pub(crate) menu_panel_width: u32,
    pub(crate) line_height: u32,
    pub(crate) line_blocks: Vec<BlockName>,
    pub(crate) side_width: u32,
    pub(crate) part_min_width: u32,
    pub(crate) part_width: u32,
    pub(crate) menu_depth: u32,
    pub(crate) sort_icons: super::sort_icons::SortIcons,
    pub(crate) reserved_keys: Vec<Shortcut>,
    pub(crate) platform: Platform,
    pub(crate) typing_blocks: Vec<BlockName>,
    pub(crate) fallbacks: Vec<(BlockName, BlockName)>,
    pub(crate) records: usize,
    pub(crate) single_record_blocks: Vec<BlockName>,
    pub(crate) record_list_blocks: Vec<BlockName>,
    pub(crate) table_blocks: Vec<BlockName>,
    pub(crate) min_column_width: u32,
    pub(crate) flag_slots: Vec<SlotName>,
    pub(crate) shared_texts: SharedTexts,
    pub(crate) field_kinds: super::field_kinds::FieldKinds,
    pub(crate) grid_layouts: super::grid_layouts::GridLayouts,
}

impl ComposeSettings {
    /// The defaults: language `en`, look `default`, the sample label `sample`, an item block `item`,
    /// a frame of 24 and an item of 32 logical pixels, at most 256 records per source.
    ///
    /// # Panics
    /// Never: the defaults are valid names.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            language: Name::parse("en").expect("a valid name"),
            look: LookName::parse("default").expect("a valid name"),
            sample_label: DisplayText::new("sample").expect("a valid text"),
            item_block: BlockName::parse("item").expect("a valid name"),
            item_blocks: BTreeMap::from([(
                BlockName::parse("tile-grid").expect("a valid name"),
                BlockName::parse("tile").expect("a valid name"),
            )]),
            tile_size: (160, 160),
            max_fields: FIELDS_DEFAULT,
            max_items: ITEMS_DEFAULT,
            max_facts: FACTS_DEFAULT,
            frame_height: 24,
            item_height: 32,
            menu_height: 24,
            menu_entry_width: 120,
            menu_panel_width: 200,
            line_height: 24,
            line_blocks: ["text", STATUS_LINE]
                .iter()
                .map(|word| BlockName::parse(word).expect("a valid name"))
                .collect(),
            side_width: 280,
            part_min_width: 96,
            part_width: 192,
            menu_depth: 4,
            sort_icons: super::sort_icons::SortIcons::default(),
            reserved_keys: Vec::new(),
            platform: Platform::Linux,
            typing_blocks: vec![BlockName::parse("form-field").expect("a valid name")],
            fallbacks: [
                (STATUS_LINE, "text"),
                (MENU_BAR, "list"),
                (MENU_ENTRY, "item"),
            ]
            .iter()
            .map(|(wanted, instead)| {
                (
                    BlockName::parse(wanted).expect("a valid name"),
                    BlockName::parse(instead).expect("a valid name"),
                )
            })
            .collect(),
            records: 256,
            single_record_blocks: vec![
                BlockName::parse("detail-page").expect("a valid name"),
                BlockName::parse("form-field").expect("a valid name"),
            ],
            table_blocks: vec![BlockName::parse("table").expect("a valid name")],
            min_column_width: super::table_scroll::MIN_COLUMN_DEFAULT,
            flag_slots: vec![SlotName::parse("problem").expect("a valid name")],
            record_list_blocks: vec![BlockName::parse("checklist").expect("a valid name")],
            shared_texts: SharedTexts::new(),
            field_kinds: super::field_kinds::FieldKinds::new(),
            grid_layouts: super::grid_layouts::GridLayouts::default(),
        }
    }

    /// With the language texts are looked up in.
    #[must_use]
    pub fn with_language(mut self, language: Name) -> Self {
        self.language = language;
        self
    }

    /// With the look every scene is drawn with.
    #[must_use]
    pub fn with_look(mut self, look: LookName) -> Self {
        self.look = look;
        self
    }

    /// With the label of the sample mark (a text object later).
    #[must_use]
    pub fn with_sample_label(mut self, sample_label: DisplayText) -> Self {
        self.sample_label = sample_label;
        self
    }

    /// With the heights of the frame and of an item (each at least 1).
    #[must_use]
    pub fn with_heights(mut self, frame: u32, item: u32) -> Self {
        self.frame_height = frame.max(1);
        self.item_height = item.max(1);
        self
    }

    /// With the item block a block uses for its item nodes instead of the default item block (`tile-grid` uses `tile` by default).
    #[must_use]
    pub fn with_item_block(mut self, block: BlockName, item: BlockName) -> Self {
        self.item_blocks.insert(block, item);
        self
    }

    /// With the size of one tile of a `tile-grid` block (each at least 1). Default: 160 by 160.
    #[must_use]
    pub fn with_tile_size(mut self, width: u32, height: u32) -> Self {
        self.tile_size = (width.max(1), height.max(1));
        self
    }

    /// With the height of one menu row (at least 1).
    #[must_use]
    pub fn with_menu_height(mut self, height: u32) -> Self {
        self.menu_height = height.max(1);
        self
    }

    /// With the width of one top-level menu entry (at least 1): an entry sits at this width, left to right, and the lines below it take the
    /// width of their entry; a bar does not split its width equally.
    #[must_use]
    pub fn with_menu_entry_width(mut self, width: u32) -> Self {
        self.menu_entry_width = width.max(1);
        self
    }

    /// With the width of the panel of an open menu (at least 1): the lines below an entry take the wider of this and the width of their
    /// entry, from the left edge of the entry, so a shortcut text is not cut. The entries of the bar keep their own width. Default: 200.
    #[must_use]
    pub fn with_menu_panel_width(mut self, width: u32) -> Self {
        self.menu_panel_width = width.max(1);
        self
    }

    /// With the height of one line of text (at least 1) and the blocks that show ONE line (a place holding such a block without a source
    /// takes this height; the other places share what is left equally).
    #[must_use]
    pub fn with_line_blocks(mut self, height: u32, blocks: Vec<BlockName>) -> Self {
        self.line_height = height.max(1);
        self.line_blocks = blocks;
        self
    }

    /// With the width of the `side` places of a `list-detail` page (at least 1); never more than half the width of the page area. The
    /// `main` places take the rest. Default: 280.
    #[must_use]
    pub fn with_side_width(mut self, width: u32) -> Self {
        self.side_width = width.max(1);
        self
    }

    /// With the default widths of a part of a `flow` frame, the block defaults `min-width` and `width` (the minimum at least 1, the wish at
    /// least the minimum); a part may say its own `min-width`, `width` and `max-width` in its settings. Defaults: 96 and 192.
    #[must_use]
    pub fn with_part_widths(mut self, min: u32, width: u32) -> Self {
        self.part_min_width = min.max(1);
        self.part_width = width.max(self.part_min_width);
        self
    }

    /// With the deepest nesting of menu lines compose draws (the top-level lines are depth 1; at least 1, at most 16); a deeper menu is
    /// refused with `menu-too-deep`.
    #[must_use]
    pub fn with_menu_depth(mut self, depth: u32) -> Self {
        self.menu_depth = depth.clamp(1, 16);
        self
    }

    /// With key combinations the trusted layer keeps IN ADDITION to the ONE table of the door (`fs-door-keys`: the OS chords and the
    /// reserved modifiers of the platform; settings can only add, never remove one). A menu shortcut that is the same combination on
    /// the platform of the settings (`Primary` resolved) is refused at compose.
    #[must_use]
    pub fn with_reserved_keys(mut self, keys: Vec<Shortcut>) -> Self {
        self.reserved_keys = keys;
        self
    }

    /// With the platform whose modifier `Primary` stands for in a written shortcut: `ctrl` on Linux and Windows (the default), `meta` on
    /// macOS. A shortcut written with `Primary` is resolved for it and then asked of the door like any other.
    #[must_use]
    pub fn with_primary_modifier(mut self, platform: Platform) -> Self {
        self.platform = platform;
        self
    }

    /// With the blocks whose node takes typing keys when it is focused (a printable key, an editing key and the clipboard combinations
    /// are the node's; every other key falls through to the window shortcuts). Default: `form-field`.
    #[must_use]
    pub fn with_typing_blocks(mut self, blocks: Vec<BlockName>) -> Self {
        self.typing_blocks = blocks;
        self
    }

    /// With the blocks that stand in for a block the engine does not list (`wanted`, `instead`): the node is composed with the block
    /// `instead` when `wanted` is not in the capabilities of the engine and `instead` is; otherwise the window is refused with
    /// `block-unsupported`. A block is never sent that the engine did not list. Default: `status-line` as `text`, `menu-bar` as `list`,
    /// `menu-entry` as `item`.
    #[must_use]
    pub fn with_fallbacks(mut self, fallbacks: Vec<(BlockName, BlockName)>) -> Self {
        self.fallbacks = fallbacks;
        self
    }

    /// With at most `count` records per source, at least 1 and at most [`RECORDS_CODE_CEILING`].
    #[must_use]
    pub fn with_records(mut self, count: usize) -> Self {
        self.records = count.clamp(1, RECORDS_CODE_CEILING);
        self
    }

    /// The kinds of value the host knows (what a field of a kind checks, hints and links).
    #[must_use]
    pub fn with_field_kinds(mut self, kinds: super::field_kinds::FieldKinds) -> Self {
        self.field_kinds = kinds;
        self
    }

    /// With the blocks that show ONE record (the first record of their source) instead of a list of items: the binds of a field set the
    /// slots of the block's own node, and the binds of the slot `fields` become one list slot of rows (`label`, `value`). Default:
    /// `detail-page`.
    #[must_use]
    pub fn with_single_record_blocks(mut self, blocks: Vec<BlockName>) -> Self {
        self.single_record_blocks = blocks;
        self
    }

    /// With the blocks that put the records of their source into ONE list slot `items` (one item node per record, at most 200) instead
    /// of item children. Default: `checklist`.
    #[must_use]
    pub fn with_record_list_blocks(mut self, blocks: Vec<BlockName>) -> Self {
        self.record_list_blocks = blocks;
        self
    }

    /// With the slots that hold a flag: a view bound to one of them is `true` while the view shows a text (a status line shows `problem`
    /// while its problem view says something) and `false` while it shows nothing. Default: `problem`.
    #[must_use]
    pub fn with_flag_slots(mut self, slots: Vec<SlotName>) -> Self {
        self.flag_slots = slots;
        self
    }

    /// The language texts are looked up in.
    #[must_use]
    pub fn language(&self) -> &Name {
        &self.language
    }
}
