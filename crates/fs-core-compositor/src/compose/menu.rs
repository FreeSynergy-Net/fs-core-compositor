//! The menu of a description as nodes: a bar node (block `menu-bar`) at the top of the content area whose children are the top-level
//! lines, each a `menu-entry` node. The lines below a line are composed ONLY while their line is open (window-local [`MenuState`]): no
//! node and no route exists for a closed submenu. A command line is a press route (the command of its source, its confirm word taken
//! from the action of the same command, and nothing else); a line whose condition does not hold is `Disabled` and so is every line below
//! it, with NO route; a line that only opens (a menu) is an opener (a press toggles it; the window keeps the state), a view line and a
//! separator have no route. Labels come from the text keys of the description, the shortcut is shown as written.
//!
//! The compositor knows no program or command by name; the block names are a convention with the engine (it lists them in its
//! capabilities), checked at compose like every block.
//!
//! Pattern: Builder (a walk over the menu tree with the node counter of [`Build`]).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{MENU_BAR, Node};

use super::build::Build;
use super::layout::Rect;
use super::menu_entry::{EntryFlag, EntryLook};
use super::note::{ComposeNote, NoteCode};
use super::refusal::{ComposeCode, ComposeRefusal, refuse};
use super::routes::Route;
use crate::description::{ElementId, MenuCondition, MenuKind, MenuLine, Text};

/// The window-local state a window is composed with (the menu and the focus). It is never stored by the description, never persisted and never leaves the window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuState {
    /// True while something is selected in the window (the condition `selected` of a line holds then).
    pub selected: bool,
    /// The lines that are open, outermost first: a path of the menu tree. Only the lines below an open line are composed.
    pub open: Vec<ElementId>,
    /// The place that has the keyboard focus (a place of a typing block), set by a press on it; the compositor owns the focus and the
    /// engine only draws the flag.
    pub focus: Option<ElementId>,
    /// What the person typed into each typing place, by place (kept by the compositor, shown as the `value` of the node, handed to the sink as the
    /// parameters of a button press). Window-local, never persisted.
    pub typed: std::collections::BTreeMap<ElementId, String>,
    /// The live editing of each typing place that was edited (text, revision, cursor, selection); `typed` is the text of it.
    pub edits: std::collections::BTreeMap<ElementId, super::edit_state::PlaceEdit>,
    /// The record that is selected (a press on an item of a list selects it): its item carries the state `Selected`, and `selected` is true.
    pub selection: Option<fs_core_value::Reference>,
    /// The first item shown of each list that does not fit, by place (scrolled by the wheel).
    pub scroll: std::collections::BTreeMap<ElementId, usize>,
    /// How far each table that is wider than its area is scrolled sideways, in pixels, by place (scrolled by the wheel).
    pub scroll_x: std::collections::BTreeMap<ElementId, u32>,
    /// The column a table is sorted by, by place (set by a press on a column head).
    pub sort: std::collections::BTreeMap<ElementId, SortChoice>,
    /// The lengths (as shares) of the parts of each `split` frame the person moved a divider of, by place.
    pub split: std::collections::BTreeMap<ElementId, Vec<u32>>,
    /// The width of the side of a `list-detail` page the person moved the divider of.
    pub side: Option<u32>,
    /// The divider the pointer holds right now (the index of the divider in the composed window): set by a press on a divider, kept while
    /// the pointer moves, gone with the release.
    pub drag: Option<usize>,
    /// The layout of a grid as this window changed it (a column resized, moved, hidden or added), by place; it wins over the layout the host
    /// handed in, until the host's layout carries the same change.
    pub grid: std::collections::BTreeMap<ElementId, fs_object_grid_layout::GridLayout>,
    /// What the pointer holds on a column head right now.
    pub head: Option<HeadGesture>,
    /// The layout of the table a resize drag started on, as the window had it before the drag (none: the host's), so that a drag that ends without
    /// a release (the focus is lost) can give it back.
    pub head_menu: Option<super::head_menu::HeadMenu>,
    /// The layout of the table a resize drag started on, as the window had it before the drag (none: the host's), so that a drag that ends without
    /// a release (the focus is lost) can give it back.
    pub held_layout: Option<(ElementId, Option<fs_object_grid_layout::GridLayout>)>,
}

/// What the pointer holds on a column head: a press that may still become a sort, a border that is dragged to resize the column, or the head
/// itself dragged to move the column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadGesture {
    /// Pressed, not moved yet: a release here sorts by the column.
    Click {
        /// The table.
        place: ElementId,
        /// The field of the column.
        field: String,
        /// Where the pointer went down.
        start: fs_core_engine::Point,
    },
    /// The right border of the column is dragged: the column is as wide as the pointer plus the grab offset is far from `left`, so a press
    /// that does not move changes nothing.
    Resize {
        /// The table.
        place: ElementId,
        /// The field of the column.
        field: String,
        /// The left edge of the column.
        left: i32,
        /// The right edge of the column when the pointer went down.
        right: i32,
        /// How far the pointer was left of the right edge when it went down (the grab offset).
        grab: i32,
    },
    /// The head is dragged: a release drops the column where the pointer is.
    Reorder {
        /// The table.
        place: ElementId,
        /// The field of the column.
        field: String,
        /// Where the pointer is now (the column title follows it, and the drop place is worked out from it).
        at: fs_core_engine::Point,
        /// How far the pointer was right of the left edge of the head when the drag began: the dragged column stands where the pointer minus this is,
        /// and its middle (not the pointer) decides the drop place.
        grab: i32,
    },
}

/// The column a table is sorted by: the field of the column and the order. A press on the head of the sorted column turns the order round; a press on
/// another head sorts by that column, ascending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortChoice {
    /// The field (the bind path) the column shows.
    pub field: String,
    /// Largest first.
    pub descending: bool,
}

impl SortChoice {
    /// What a press on the head of `field` makes of the choice `now` of a table: the first press sorts ascending, the next on the same head the
    /// other way round, then back.
    #[must_use]
    pub fn after_press(now: Option<&Self>, field: &str) -> Self {
        let descending = now.is_some_and(|choice| choice.field == field && !choice.descending);
        Self {
            field: field.to_owned(),
            descending,
        }
    }
}

/// Whether a line with this condition is valid only while something is selected. The ONE place that knows the conditions: the entry
/// of the menu, the route of a press and the table of shortcuts all ask here.
#[must_use]
pub(crate) fn needs_selection(on: Option<&MenuCondition>) -> bool {
    match on {
        None => false,
        Some(MenuCondition::Selected) => true,
    }
}

impl Build<'_> {
    /// The bar node for the menu of the description, or none when the description has no menu line.
    pub(crate) fn menu_bar(&mut self, area: Rect) -> Result<Option<Node>, ComposeRefusal> {
        let lines = &super::standard::expanded(&self.description.menu, self.settings.platform);
        if lines.is_empty() {
            return Ok(None);
        }
        let mut bar = self.container(MENU_BAR, area)?;
        self.menu_nodes.insert(bar.id);
        // An entry sits at the width of its text setting, left to right (the last one is cut at the bar's edge), never at a share of the
        // bar. An entry with no room left at all is not drawn and the result carries a note that names it (an overflow menu comes later).
        let mut x = area.x;
        let end = area
            .x
            .saturating_add(i32::try_from(area.width).unwrap_or(i32::MAX));
        for line in lines {
            let left = u32::try_from(end.saturating_sub(x)).unwrap_or(0);
            if left == 0 {
                self.notes.push(ComposeNote::new(
                    NoteCode::MenuBarOverflow,
                    line.element.clone(),
                ));
                continue;
            }
            let width = self.settings.menu_entry_width.min(left);
            let at = Rect { x, width, ..area };
            bar.children.push(self.entry(line, at, &[], true)?);
            x = x.saturating_add(i32::try_from(width).unwrap_or(i32::MAX));
        }
        Ok(Some(bar))
    }

    fn entry(
        &mut self,
        line: &MenuLine,
        area: Rect,
        above: &[ElementId],
        parent_enabled: bool,
    ) -> Result<Node, ComposeRefusal> {
        let depth = u32::try_from(above.len())
            .unwrap_or(u32::MAX)
            .saturating_add(1);
        if depth > self.settings.menu_depth {
            return Err(refuse(
                ComposeCode::MenuTooDeep,
                "depth",
                &depth.to_string(),
            ));
        }
        // The label: the message of the description, else the shared text, else the KEY itself (never blank, never a literal of ours). A
        // standard line (made by the expansion) takes its label from the shared pack only, never from the description: a description
        // cannot word the shell's own line as something else.
        let shown = line.label.as_ref().map(|key| {
            let own = if line.standard {
                None
            } else {
                self.message(key)
            };
            own.or_else(|| {
                self.settings
                    .shared_texts
                    .lookup(key, &self.settings.language)
            })
            .unwrap_or_else(|| key.as_str())
            .to_owned()
        });
        // A line is enabled only while every line above it is.
        let enabled = parent_enabled && (!needs_selection(line.on.as_ref()) || self.menu.selected);
        let look = EntryLook {
            label: shown.as_deref(),
            shortcut: line.shortcut.as_ref().map(Text::as_str),
            flags: [
                (line.kind == MenuKind::Separator).then_some(EntryFlag::Separator),
                (!enabled).then_some(EntryFlag::Disabled),
            ]
            .into_iter()
            .flatten()
            .collect(),
        };
        let node = self.menu_entry_node(&look, area)?;
        let mut path = above.to_vec();
        path.push(line.element.clone());
        let mut node = node;
        if enabled
            && line.kind == MenuKind::Command
            && let Some((source, command)) = &line.command
        {
            let confirm =
                line.confirm || super::keys::confirm_of(self.description, *source, command);
            self.routes.insert(
                node.id,
                Route {
                    source: *source,
                    record: None,
                    command: command.clone(),
                    confirm,
                    needs_selection: needs_selection(line.on.as_ref()),
                    shell: super::standard::shell_of(line),
                },
            );
        }
        if enabled && !line.children.is_empty() {
            self.openers.insert(node.id, path.clone());
        }
        // The lines below a line exist only while their line is open: one row each below it, from the left edge of their parent, at the
        // wider of the width of the parent and the width of the menu panel (a shortcut text must not be cut).
        if self.menu.open.contains(&line.element) {
            for (index, child) in line.children.iter().enumerate() {
                let rows = u32::try_from(index + 1).unwrap_or(u32::MAX);
                let offset = self.settings.menu_height.saturating_mul(rows);
                let below = Rect {
                    y: area
                        .y
                        .saturating_add(i32::try_from(offset).unwrap_or(i32::MAX)),
                    width: area.width.max(self.settings.menu_panel_width),
                    height: self.settings.menu_height,
                    ..area
                };
                node.children
                    .push(self.entry(child, below, &path, enabled)?);
            }
        }
        Ok(node)
    }
}
