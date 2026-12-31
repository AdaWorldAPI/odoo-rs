//! Columns that are asked for together. Where each is, and what its values are, is worked
//! out once, and then a cell is read where it lies: a number is taken from its lane, and a
//! text is the codebook's.

use std::collections::BTreeMap;

use lance_graph_contract::pg_row::{is_absent, write_cell, AbsentAs, LaneEncoding, PgColumn};
use lance_graph_mask_risc::LaneRef;
use lance_graph_pg_row::IntoLaneRef;
use od_orm::database::Near;

use crate::Resident;

/// What the texts of a type are. `None`: a type that is not known here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Bool,
    Int,
    Number,
    Text,
    Time,
    Json,
}

impl Kind {
    fn of(ty: &str) -> Option<Self> {
        Some(match ty.split('(').next().unwrap_or(ty).trim_end() {
            "boolean" => Self::Bool,
            "smallint" | "integer" | "bigint" => Self::Int,
            "numeric" | "real" | "double precision" => Self::Number,
            "character varying" | "text" | "date" => Self::Text,
            "timestamp" | "timestamp without time zone" if !ty.contains("with time zone") => {
                Self::Time
            }
            "json" | "jsonb" => Self::Json,
            _ => return None,
        })
    }

    /// The cell that PostgreSQL prints like this.
    fn cell(self, text: &str) -> Near<'_> {
        match self {
            Self::Bool => Near::Bool(text == "t"),
            Self::Int => text.parse().map_or(Near::Number(text), Near::Int),
            Self::Number => Near::Number(text),
            Self::Text => Near::Text(text),
            Self::Time => Near::Time(text),
            Self::Json => Near::Json(text),
        }
    }
}

/// The texts of a column by their codes, as far as somebody read them.
#[derive(Debug, Default)]
pub(crate) struct Texts(Vec<Option<Box<str>>>);

impl Texts {
    fn of(&mut self, code: u32, read: impl FnOnce() -> Option<String>) -> Option<&str> {
        let at = usize::try_from(code).ok()?;
        if self.0.len() <= at {
            self.0.resize(at + 1, None);
        }
        let text = &mut self.0[at];
        if text.is_none() {
            *text = Some(read()?.into());
        }
        text.as_deref()
    }
}

/// One column: where it is, and what it holds.
#[derive(Debug)]
struct Place {
    part: usize,
    column: usize,
    held: PgColumn,
    kind: Kind,
}

/// The columns that somebody asks for, in the order of that.
#[derive(Debug)]
pub(crate) struct View {
    names: Vec<Box<str>>,
    places: Vec<Place>,
}

impl View {
    /// `None` where a column is not there, or its type is not known.
    pub(crate) fn new(
        parts: &[Resident],
        columns: &[&str],
        at: impl Fn(&str) -> Option<(usize, usize)>,
    ) -> Option<Self> {
        let place = |name: &&str| {
            let (part, column) = at(name)?;
            let of = &parts[part];
            Some(Place {
                part,
                column,
                held: of.table.shape()[column].col,
                kind: Kind::of(&of.columns[column].ty)?,
            })
        };
        Some(Self {
            names: columns.iter().map(|name| (*name).into()).collect(),
            places: columns.iter().map(place).collect::<Option<_>>()?,
        })
    }

    pub(crate) fn is_of(&self, columns: &[&str]) -> bool {
        self.names.len() == columns.len() && self.names.iter().zip(columns).all(|(a, b)| **a == **b)
    }

    /// Gives `read` the cells at these positions, column by column. `None` where the lanes
    /// are not to be read: what was given before is no answer.
    pub(crate) fn read(
        &self,
        parts: &[Resident],
        texts: &mut BTreeMap<(usize, usize), Texts>,
        at: &[usize],
        read: &mut dyn FnMut(usize, Near<'_>),
    ) -> Option<()> {
        // Whether the binding still holds is asked once for each part.
        let mut lanes: Vec<Vec<(LaneRef<'_>, &[u64])>> = Vec::new();
        for (n, part) in parts.iter().enumerate() {
            let mut of = Vec::new();
            if self.places.iter().any(|place| place.part == n) {
                let w = part.table.witness();
                let all = w
                    .binding
                    .borrow_all_present_bound(w.store, w.frames, w.source);
                for (at, lane) in all.ok()?.enumerate() {
                    let (field, lane, presence) = lane.ok()?;
                    if usize::from(field) != at {
                        return None;
                    }
                    of.push((lane.lane_ref(), presence));
                }
            }
            lanes.push(of);
        }
        let mut printed = String::new();
        for (n, place) in self.places.iter().enumerate() {
            let (lane, presence) = *lanes[place.part].get(place.column)?;
            let of = &parts[place.part].table;
            let name = &of.shape()[place.column].name;
            let texts = texts.entry((place.part, place.column)).or_default();
            for at in at {
                let (present, value) = cell(lane, presence, *at)?;
                let cell = match (place.held.encoding, place.kind) {
                    _ if is_absent(present, value) => match place.held.absent {
                        AbsentAs::Null => Near::Null,
                        AbsentAs::EmptyText => place.kind.cell(""),
                    },
                    (LaneEncoding::Bool, Kind::Bool) => Near::Bool(value != 0),
                    (LaneEncoding::Signed, Kind::Int) => Near::Int(value.cast_signed().into()),
                    (LaneEncoding::Unsigned, Kind::Int) => Near::Int(value.into()),
                    (LaneEncoding::TextCode, kind) => {
                        kind.cell(texts.of(value, || of.code_key(name, value))?)
                    }
                    (_, kind) => {
                        printed.clear();
                        write_cell(&place.held, present, value, None, &mut printed).ok()?;
                        kind.cell(&printed)
                    }
                };
                read(n, cell);
            }
        }
        Some(())
    }
}

/// Whether there is a value at a position, and its bits.
fn cell(lane: LaneRef<'_>, presence: &[u64], at: usize) -> Option<(bool, u32)> {
    let value = match lane {
        LaneRef::U32(lane) => *lane.get(at)?,
        LaneRef::I32(lane) => lane.get(at)?.cast_unsigned(),
        _ => return None,
    };
    Some((presence.get(at / 64)? >> (at % 64) & 1 == 1, value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value as Json;

    /// As `SELECT row_to_json(q)` has them.
    #[test]
    fn a_cell_as_json_has_it() {
        for (ty, text, json) in [
            ("boolean", "t", "true"),
            ("integer", "-7", "-7"),
            ("numeric", "12.50", "12.50"),
            ("numeric(16,2)", "0.10", "0.10"),
            ("numeric", "NaN", "\"NaN\""),
            ("double precision", "1e+20", "1e+20"),
            ("character varying(64)", "5", "\"5\""),
            ("date", "2024-01-31", "\"2024-01-31\""),
            (
                "timestamp without time zone",
                "2024-01-31 10:00:00.5",
                "\"2024-01-31T10:00:00.5\"",
            ),
            ("jsonb", "{\"en_US\": \"a\"}", "{\"en_US\":\"a\"}"),
        ] {
            let json: Json = serde_json::from_str(json).unwrap();
            let cell = Kind::of(ty).unwrap().cell(text);
            assert_eq!(cell.json(), Some(json), "{ty} {text:?}");
        }
        assert_eq!(Near::Null.json(), Some(Json::Null));
        assert_eq!(Kind::of("timestamp with time zone"), None);
        assert_eq!(Kind::of("integer[]"), None);
    }
}
