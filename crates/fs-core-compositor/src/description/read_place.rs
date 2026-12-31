//! The pages and their places: a place holds exactly one of `block` or `frame`; a frame has children `[[page.place.place]]`. The name of
//! a place is the key `at`; settings are ONE table `set = { name = "value" }`.
//!
//! Pattern: Composite reader (recursion over places) with the cursor of `fields.rs`.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::SlotName;

use super::code::{DescriptionCode, DescriptionRefusal, refuse_at};
use super::fields::Fields;
use super::limits::OTHER_ROWS_CEILING;
use super::model::{Bind, BindFrom, BlockPlace, FramePlace, Page, Place, PlaceContent, Setting};
use super::names::{CommandName, FieldName, Name, Text};
use super::read::{Reader, element, require_block, rows_of};
use super::words::{BindRole, Navigation, PageFrame, PlaceFrame};

type Found<T> = Result<T, DescriptionRefusal>;

/// The settings of a place: names are unique by the table itself and kept in byte order of the name.
fn settings(row: &mut Fields) -> Found<Vec<Setting>> {
    let Some(table) = row.raw_table("set")? else {
        return Ok(Vec::new());
    };
    if table.len() as u64 > u64::from(OTHER_ROWS_CEILING) {
        return Err(row
            .fail(DescriptionCode::TooMany, "set")
            .with_text("what", "settings"));
    }
    table
        .into_iter()
        .map(|(key, value)| {
            let name = Name::parse(&key).ok_or_else(|| {
                row.fail(DescriptionCode::NameBad, "set")
                    .with_text("what", "name")
            })?;
            let text = value.as_str().and_then(Text::parse);
            let value = text.ok_or_else(|| row.fail(DescriptionCode::TypeWrong, "set"))?;
            Ok(Setting { name, value })
        })
        .collect()
}

fn bind(row: &mut Fields) -> Found<Bind> {
    let element = element(row)?;
    let slot = row.req_typed("slot", "slot", |t| SlotName::parse(t).ok())?;
    let nth = row.uint("nth")?.unwrap_or(0);
    let field = row.typed("field", "field-name", FieldName::parse)?;
    let role = row.word::<BindRole>("role")?;
    let grouping = row.typed("grouping", "name", Name::parse)?;
    let order = row.typed("order", "name", Name::parse)?;
    let command = row.typed("command", "command", CommandName::parse)?;
    let lock = row.flag("lock")?.unwrap_or(false);
    let view = row.typed("view", "name", Name::parse)?;
    let chosen = u8::from(field.is_some())
        + u8::from(grouping.is_some())
        + u8::from(order.is_some())
        + u8::from(command.is_some())
        + u8::from(lock)
        + u8::from(view.is_some());
    if chosen > 1 {
        return Err(refuse_at(DescriptionCode::BindSelectorTwice, row.at()));
    }
    let from = match (field, grouping, order, command) {
        (Some(path), ..) => {
            let role = role.ok_or_else(|| row.fail(DescriptionCode::KeyMissing, "role"))?;
            BindFrom::Field { path, role }
        }
        (_, Some(name), ..) => BindFrom::Grouping(name),
        (_, _, Some(name), _) => BindFrom::Order(name),
        (_, _, _, Some(name)) => BindFrom::Command(name),
        _ if lock => BindFrom::Lock,
        _ => view.map_or(BindFrom::Records, BindFrom::View),
    };
    if role.is_some() && !matches!(from, BindFrom::Field { .. }) {
        return Err(row.fail(DescriptionCode::KeyUnknown, "role"));
    }
    Ok(Bind {
        element,
        slot,
        nth,
        from,
        source: row.uint("source")?,
        kind: row.typed("kind", "name", Name::parse)?,
        secret: row.flag("secret")?.unwrap_or(false),
    })
}

impl Reader<'_> {
    pub(crate) fn pages(&mut self, parent: &mut Fields) -> Found<Vec<Page>> {
        let ceiling = self.limits.pages;
        rows_of(parent, "page", "pages", ceiling, |row| {
            Ok(Page {
                element: element(row)?,
                name: row.req_typed("page", "name", Name::parse)?,
                frame: row.req_word::<PageFrame>("frame")?,
                navigation: row
                    .word::<Navigation>("navigation")?
                    .unwrap_or(Navigation::Single),
                places: self.places(row, 1)?,
            })
        })
    }

    fn places(&mut self, parent: &mut Fields, depth: u32) -> Found<Vec<Place>> {
        if depth > self.limits.nesting {
            return Err(refuse_at(DescriptionCode::NestingTooDeep, parent.at())
                .with_number("ceiling", self.limits.nesting.into()));
        }
        let ceiling = self.limits.places;
        rows_of(parent, "place", "places", ceiling, |row| {
            self.places += 1;
            if self.places > self.limits.places {
                return Err(row
                    .fail(DescriptionCode::TooMany, "place")
                    .with_text("what", "places")
                    .with_number("count", self.places.into())
                    .with_number("ceiling", self.limits.places.into()));
            }
            self.place(row, depth)
        })
    }

    fn place(&mut self, row: &mut Fields, depth: u32) -> Found<Place> {
        let element = element(row)?;
        let at = row.req_typed("at", "name", Name::parse)?;
        let (has_block, has_frame) = (row.has("block"), row.has("frame"));
        let set = settings(row)?;
        let content = match (has_block, has_frame) {
            (true, false) => PlaceContent::Block(BlockPlace {
                block: require_block(row, self.known)?,
                source: row.uint("source")?,
                title: row.typed("title", "name", Name::parse)?,
                text: row.typed("text", "name", Name::parse)?,
                set,
                binds: rows_of(row, "bind", "binds", OTHER_ROWS_CEILING, bind)?,
            }),
            (false, true) => PlaceContent::Frame(FramePlace {
                frame: row.req_word::<PlaceFrame>("frame")?,
                set,
                children: self.places(row, depth + 1)?,
            }),
            _ => return Err(refuse_at(DescriptionCode::PlaceKindBad, row.at())),
        };
        Ok(Place {
            element,
            at,
            content,
        })
    }
}
