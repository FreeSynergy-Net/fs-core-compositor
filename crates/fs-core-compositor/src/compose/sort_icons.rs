//! The mark of a sorted column head: the NAMES of two icons (a picture by name, resolved by the engine from the icon set outside the code, so a
//! person or a style can replace them), one for each direction. The text word `order` stays on the head for the words of the screen and for an
//! engine that has no such icon; the drawn mark is the icon.
//!
//! Pattern: Value object (two checked picture names) and one function that puts them on a head node.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_component::grid::GridColumn;
use fs_core_compositor_component::grid::SortOrder;
use fs_core_engine::{Node, PictureName, SlotValue};

use super::build::{slot, text};
use super::refusal::ComposeRefusal;
use super::settings::ComposeSettings;

/// The two icon names of the order mark.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SortIcons {
    pub(crate) ascending: PictureName,
    pub(crate) descending: PictureName,
}

impl Default for SortIcons {
    /// The names of the icon set: `sort-ascending` and `sort-descending`.
    fn default() -> Self {
        Self {
            ascending: PictureName::parse("sort-ascending").expect("a valid name"),
            descending: PictureName::parse("sort-descending").expect("a valid name"),
        }
    }
}

impl ComposeSettings {
    /// With these icon names for the order mark of a sorted column head (default `sort-ascending` and `sort-descending`).
    #[must_use]
    pub fn with_sort_icons(mut self, ascending: PictureName, descending: PictureName) -> Self {
        self.sort_icons = SortIcons {
            ascending,
            descending,
        };
        self
    }
}

/// The slots of the order of a column head: the text `order` (`ascending` or `descending`) and the picture `order-icon`; none while the
/// column is not the one the list is sorted by.
pub(super) fn with_order(
    node: Node,
    column: &GridColumn,
    settings: &ComposeSettings,
) -> Result<Node, ComposeRefusal> {
    let Some(order) = column.order else {
        return Ok(node);
    };
    let icon = match order {
        SortOrder::Ascending => settings.sort_icons.ascending.clone(),
        SortOrder::Descending => settings.sort_icons.descending.clone(),
    };
    Ok(node
        .with_slot(
            slot("order")?,
            SlotValue::Text(text(order.word(), "order")?),
        )
        .with_slot(slot("order-icon")?, SlotValue::Picture(icon)))
}
