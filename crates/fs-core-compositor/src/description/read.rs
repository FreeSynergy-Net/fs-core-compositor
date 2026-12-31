//! The ONE reader of a frontend description: bounded text in, the typed [`Description`] or the first refusal out. Unknown keys, the
//! undefined trigger word and unknown block names are refused (the reader never widens to fit a description; the description is fixed).
//!
//! Pattern: Adapter (TOML tree to model) with a closed-schema cursor (`Fields`) and a fail-fast result.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::BlockName;

use super::check::check_references;
use super::code::{DescriptionCode, DescriptionRefusal, refuse_at};
use super::fields::Fields;
use super::limits::{OTHER_ROWS_CEILING, ReadLimits};
use super::model::{Action, Description, Message, Requires, Schema, Source, View, ViewOrder};
use super::names::{CommandName, ElementId, KnownBlocks, Name, ScopeToken, Text};
use super::sample::Sample;
use super::words::{Confirmation, DROPPED_TRIGGER_WORDS, MenuCondition, OrderBy, Trigger, Word};

type Found<T> = Result<T, DescriptionRefusal>;

/// The counters and inputs of one reading.
pub(crate) struct Reader<'a> {
    pub(crate) limits: ReadLimits,
    pub(crate) known: &'a KnownBlocks,
    pub(crate) places: u32,
    pub(crate) menu_lines: u32,
}

/// Reads one description.
///
/// `known` is the list of block names the catalog knows (an input, not a dependency); `limits` are checked against the code ceilings.
///
/// # Errors
/// The first refusal, with a code of `DescriptionCode` and its parameters: `limits-bad`, `input-too-large`, `toml-invalid`,
/// `key-unknown`, `key-missing`, `type-wrong`, `name-bad`, `word-unknown`, `trigger-unknown`, `trigger-not-ported`, `block-unknown`,
/// `schema-old`, `schema-new`, `kind-unsupported`, `too-many`, `nesting-too-deep`, `place-kind-bad`, `bind-selector-twice`,
/// `element-twice`, `source-number-bad`, `action-target-unknown`, `sample-too-deep`, `exec-not-in-schema-4`.
pub fn read_description(text: &str, known: &KnownBlocks, limits: ReadLimits) -> Found<Description> {
    let limits = limits.check()?;
    if text.len() > limits.input_bytes {
        return Err(refuse_at(DescriptionCode::InputTooLarge, "")
            .with_number("bytes", text.len() as u64)
            .with_number("ceiling", limits.input_bytes as u64));
    }
    let table: toml::Table = text.parse().map_err(|error: toml::de::Error| {
        let line = error.span().map_or(0, |span| {
            text[..span.start.min(text.len())].matches('\n').count() + 1
        });
        refuse_at(DescriptionCode::TomlInvalid, "").with_number("line", line as u64)
    })?;
    let mut reader = Reader {
        limits,
        known,
        places: 0,
        menu_lines: 0,
    };
    let description = reader.description(Fields::root(table))?;
    check_references(&description)?;
    Ok(description)
}

fn schema(fields: &mut Fields) -> Found<Schema> {
    let found = fields.req_uint("schema")?;
    match found {
        Schema::OLDEST => Ok(Schema::V3),
        Schema::NEWEST => Ok(Schema::V4),
        _ => {
            let code = if found < Schema::OLDEST {
                DescriptionCode::SchemaOld
            } else {
                DescriptionCode::SchemaNew
            };
            Err(fields
                .fail(code, "schema")
                .with_number("found", found.into())
                .with_number("known", Schema::NEWEST.into()))
        }
    }
}

impl Reader<'_> {
    fn description(&mut self, mut f: Fields) -> Found<Description> {
        let schema = schema(&mut f)?;
        let kind = f.req_text("kind")?;
        if kind != "frontend" {
            return Err(f
                .fail(DescriptionCode::KindUnsupported, "kind")
                .with_text("kind", kind));
        }
        let exec = match schema {
            Schema::V3 => Some(f.req_typed("exec", "name", Name::parse)?),
            Schema::V4 if f.has("exec") => {
                return Err(f.fail(DescriptionCode::ExecNotInSchema4, "exec"));
            }
            Schema::V4 => None,
        };
        let description = Description {
            schema,
            id: f.req_typed("id", "name", Name::parse)?,
            extends: f.req_typed("extends", "text", Text::parse)?,
            exec,
            title: f.req_typed("title", "name", Name::parse)?,
            style: f.typed("style", "name", Name::parse)?,
            requires: rows_of(&mut f, "requires", "requires", OTHER_ROWS_CEILING, requires)?,
            sources: sources(&mut f, self.limits.sources)?,
            menu: self.menu(&mut f)?,
            pages: self.pages(&mut f)?,
            actions: rows_of(&mut f, "action", "actions", self.limits.actions, action)?,
            views: rows_of(&mut f, "view", "views", OTHER_ROWS_CEILING, |row| {
                view(row, self.known)
            })?,
            messages: rows_of(&mut f, "message", "messages", self.limits.messages, message)?,
            sample: match f.raw_table("sample")? {
                Some(table) => Some(Sample::from_table(table, self.limits.sample_depth)?),
                None => None,
            },
        };
        f.finish()?;
        Ok(description)
    }
}

/// Reads every row of a list with `one`, then refuses the keys it did not read.
pub(crate) fn rows_of<T>(
    parent: &mut Fields,
    key: &str,
    what: &str,
    ceiling: u32,
    mut one: impl FnMut(&mut Fields) -> Found<T>,
) -> Found<Vec<T>> {
    let mut out = Vec::new();
    for mut row in parent.rows(key, what, ceiling)? {
        out.push(one(&mut row)?);
        row.finish()?;
    }
    Ok(out)
}

pub(crate) fn element(row: &mut Fields) -> Found<ElementId> {
    row.req_typed("elem", "element", ElementId::parse)
}

fn requires(row: &mut Fields) -> Found<Requires> {
    Ok(Requires {
        element: element(row)?,
        contract: row.req_typed("contract", "text", Text::parse)?,
    })
}

fn sources(parent: &mut Fields, ceiling: u32) -> Found<Vec<Source>> {
    let mut position = 0_u32;
    rows_of(parent, "source", "sources", ceiling, |row| {
        position += 1;
        let element = element(row)?;
        let number = row.req_uint("n")?;
        if number != position {
            return Err(row
                .fail(DescriptionCode::SourceNumberBad, "n")
                .with_number("source", number.into())
                .with_number("count", position.into()));
        }
        Ok(Source {
            element,
            number,
            contract: row.req_typed("contract", "text", Text::parse)?,
            data_type: row.req_typed("type", "text", Text::parse)?,
            scope: row.req_typed("scope", "scope-token", ScopeToken::parse)?,
        })
    })
}

fn trigger(row: &mut Fields) -> Found<Trigger> {
    let word = row.text("trigger")?.unwrap_or_else(|| "button".to_owned());
    Trigger::from_word(&word).ok_or_else(|| {
        let code = if DROPPED_TRIGGER_WORDS.contains(&word.as_str()) {
            DescriptionCode::TriggerNotPorted
        } else {
            DescriptionCode::TriggerUnknown
        };
        refuse_at(code, row.at()).with_text("word", word)
    })
}

fn action(row: &mut Fields) -> Found<Action> {
    Ok(Action {
        element: element(row)?,
        at: row.typed("at", "element", ElementId::parse)?,
        trigger: trigger(row)?,
        source: row.req_uint("source")?,
        command: row.req_typed("command", "command", CommandName::parse)?,
        confirm: row.word::<Confirmation>("confirm")?.is_some(),
        on: row.word::<MenuCondition>("on")?,
    })
}

fn block_name(row: &mut Fields, key: &str, known: &KnownBlocks) -> Found<Option<BlockName>> {
    let Some(text) = row.text(key)? else {
        return Ok(None);
    };
    let block = BlockName::parse(&text).map_err(|_| {
        row.fail(DescriptionCode::NameBad, key)
            .with_text("what", "block")
    })?;
    if known.contains(&block) {
        Ok(Some(block))
    } else {
        Err(refuse_at(DescriptionCode::BlockUnknown, row.at()).with_text("block", text))
    }
}

pub(crate) fn require_block(row: &mut Fields, known: &KnownBlocks) -> Found<BlockName> {
    block_name(row, "block", known)?.ok_or_else(|| row.fail(DescriptionCode::KeyMissing, "block"))
}

fn view(row: &mut Fields, known: &KnownBlocks) -> Found<View> {
    Ok(View {
        element: element(row)?,
        name: row.req_typed("view", "name", Name::parse)?,
        block: block_name(row, "block", known)?,
        grouping: row.typed("grouping", "name", Name::parse)?,
        orders: rows_of(row, "order", "view-orders", OTHER_ROWS_CEILING, |order| {
            Ok(ViewOrder {
                element: element(order)?,
                by: order.word::<OrderBy>("by")?.unwrap_or(OrderBy::Field),
                name: order.req_typed("name", "name", Name::parse)?,
                descending: order.flag("descending")?.unwrap_or(false),
            })
        })?,
    })
}

fn message(row: &mut Fields) -> Found<Message> {
    Ok(Message {
        element: element(row)?,
        key: row.req_typed("key", "name", Name::parse)?,
        lang: row.req_typed("lang", "name", Name::parse)?,
        text: row.req_typed("text", "text", Text::parse)?,
    })
}
