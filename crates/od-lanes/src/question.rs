//! A question about the rows of one table, asked of the lanes.

use std::cmp::Ordering;
use std::sync::Arc;

use lance_graph_contract::pg_row::LaneEncoding;
use lance_graph_intake::{parse_epoch_days, parse_epoch_seconds, SelectionRef};
use lance_graph_mask_risc::LaneRef;
use lance_graph_pg_row::{bound_validity, ColumnSpec, IntoLaneRef, PgRowRefusal, Reader};
use lance_graph_quack::bind::{Binder, Pattern};
use lance_graph_quack::{Agg, Cmp, Col, Filter, Mask, Query};

use crate::{Order, Resident};

/// A comparison. `Lt` is less than, and so on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Op {
    fn holds(self, found: Ordering) -> bool {
        match self {
            Op::Eq => found.is_eq(),
            Op::Ne => found.is_ne(),
            Op::Lt => found.is_lt(),
            Op::Le => found.is_le(),
            Op::Gt => found.is_gt(),
            Op::Ge => found.is_ge(),
        }
    }

    /// As SQL writes it.
    #[must_use]
    pub fn sql(self) -> &'static str {
        match self {
            Op::Eq => "=",
            Op::Ne => "<>",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            Op::Ge => ">=",
        }
    }
}

/// What a row is kept for. It is true, false or, where something is NULL,
/// neither, as in SQL; a row is kept when it is true.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Test {
    /// The column against a value, spelled as PostgreSQL prints it.
    Is(String, Op, String),
    /// The column is one of these values.
    In(String, Vec<String>),
    /// `LIKE`, on a column of texts.
    Like(String, String),
    /// The column is NULL.
    Null(String),
    All(Vec<Test>),
    Any(Vec<Test>),
    Not(Box<Test>),
}

impl Test {
    /// Whether something in it is true or false of every row, which Quack does not ask.
    pub(crate) fn has_constant(&self) -> bool {
        match self {
            Test::All(tests) | Test::Any(tests) => {
                tests.is_empty() || tests.iter().any(Test::has_constant)
            }
            Test::Not(test) => test.has_constant(),
            _ => false,
        }
    }
}

/// Why a question has no answer here.
#[derive(Debug, Clone, PartialEq)]
pub enum Refused {
    NoColumn(String),
    /// The text is no value of the column's type.
    NoValue(String, String),
    /// The values of the column's type have no order, or it is not known when
    /// they are equal.
    NoOrder(String),
    Read(PgRowRefusal),
}

impl From<PgRowRefusal> for Refused {
    fn from(e: PgRowRefusal) -> Self {
        Refused::Read(e)
    }
}

/// A column in the lanes, for its order: two rows compare as these numbers do.
pub(crate) struct Column<'a> {
    lane: LaneRef<'a>,
    presence: &'a [u64],
    /// The rank of each code, or nothing where the lane has the value itself.
    ranks: Arc<Vec<u32>>,
}

impl Column<'_> {
    /// `None` for NULL.
    pub(crate) fn at(&self, at: usize) -> Option<i64> {
        if self.presence[at / 64] >> (at % 64) & 1 == 0 {
            return None;
        }
        let value = match self.lane {
            LaneRef::I32(lane) => i64::from(lane[at]),
            LaneRef::U32(lane) => i64::from(lane[at]),
            _ => return None,
        };
        let rank = |code: usize| self.ranks.get(code).copied().map(i64::from);
        match self.ranks.is_empty() {
            true => Some(value),
            false => usize::try_from(value).ok().and_then(rank),
        }
    }
}

/// No row has this code: the codebook gives them out from 1.
const NO_CODE: u32 = u32::MAX;

impl Resident {
    /// The rows for which `test` is true, a bit for each position.
    pub fn keep(&self, test: &Test) -> Result<Vec<u64>, Refused> {
        let mut nullable = Vec::new();
        let filter = self.lower(test, &mut nullable)?;
        let query = Query {
            filter: filter.sql_where(&nullable),
            agg: Agg::Rows,
        };
        let w = self.table.witness();
        let spec = |c| ColumnSpec {
            name: "",
            col: c,
            codes: None,
        };
        let specs: Vec<ColumnSpec> = self.table.shape().iter().map(|c| spec(c.col)).collect();
        let reader = Reader::open(w.binding, w.store, w.frames, w.source, &specs)?;
        let validity = reader.validity_planes()?;
        let validity: Vec<&[u64]> = validity.iter().map(Vec::as_slice).collect();
        Ok(reader.keep_bound(&query, &validity)?)
    }

    /// The rank of each code of a column in the order that a statement sorts it in; equal
    /// texts have one rank. Empty for a lane that has the values. `None` where the order
    /// is not known.
    pub(crate) fn ranks(&self, column: usize) -> Option<Vec<u32>> {
        let shape = &self.table.shape()[column];
        if shape.col.encoding != LaneEncoding::TextCode {
            return Some(Vec::new());
        }
        let order = self.columns[column].order;
        let order = order.sorts(&self.columns[column].ty)?;
        let codes = self.codes(u16::try_from(column).ok()?, &Pattern::like("%")?)?;
        let text = |code: u32| match code {
            // The empty text, where the column has it so.
            0 => Some(String::new()),
            code => self.table.code_key(&shape.name, code),
        };
        let texts = codes.into_iter().map(|code| Some((text(code)?, code)));
        let mut texts: Vec<(String, u32)> = texts.collect::<Option<_>>()?;
        if texts
            .iter()
            .any(|(text, _)| order.compare(text, text).is_none())
        {
            return None;
        }
        // Each is a value of the type, and such values compare.
        let compare = |a: &str, b: &str| order.compare(a, b).unwrap_or(Ordering::Equal);
        texts.sort_by(|a, b| compare(&a.0, &b.0));
        let last = texts
            .iter()
            .map(|(_, code)| *code)
            .max()
            .unwrap_or_default();
        let mut ranks = vec![0; last as usize + 1];
        let mut rank = 0;
        for (at, (text, code)) in texts.iter().enumerate() {
            if at > 0 && compare(&texts[at - 1].0, text).is_ne() {
                rank += 1;
            }
            ranks[*code as usize] = rank;
        }
        Some(ranks)
    }

    /// The column where it is, with what [`Resident::ranks`] gave for it.
    pub(crate) fn placed(&self, column: usize, ranks: Arc<Vec<u32>>) -> Option<Column<'_>> {
        let w = self.table.witness();
        let lanes = w
            .binding
            .borrow_all_present_bound(w.store, w.frames, w.source);
        let (field, lane, presence) = lanes.ok()?.nth(column)?.ok()?;
        (usize::from(field) == column).then_some(Column {
            lane: lane.lane_ref(),
            presence,
            ranks,
        })
    }

    fn lower(&self, test: &Test, nullable: &mut Vec<(Col, Mask)>) -> Result<Filter, Refused> {
        let mut each = |tests: &[Test]| -> Result<Vec<Filter>, Refused> {
            tests.iter().map(|t| self.lower(t, nullable)).collect()
        };
        Ok(match test {
            Test::All(tests) => Filter::and(each(tests)?),
            Test::Any(tests) => Filter::or(each(tests)?),
            Test::Not(test) => Filter::negate(self.lower(test, nullable)?),
            Test::Null(column) => Filter::is_null(bound_validity(self.column(column)?)),
            Test::Is(column, op, value) => {
                let k = self.column(column)?;
                nullable.push((Col(k), bound_validity(k)));
                self.compare(k, *op, value)?
            }
            Test::In(column, values) => {
                let k = self.column(column)?;
                nullable.push((Col(k), bound_validity(k)));
                let one = |v: &String| self.compare(k, Op::Eq, v);
                let mut any = values.iter().map(one).collect::<Result<Vec<_>, _>>()?;
                if any.is_empty() {
                    let shape = &self.table.shape()[usize::from(k)];
                    any.push(match shape.col.encoding {
                        LaneEncoding::Signed => none_signed(k),
                        _ => never(k),
                    });
                }
                Filter::or(any)
            }
            Test::Like(column, pattern) => {
                let k = self.column(column)?;
                nullable.push((Col(k), bound_validity(k)));
                if self.columns[usize::from(k)].order == Order::Unknown {
                    return Err(Refused::NoOrder(column.clone()));
                }
                let no = || Refused::NoValue(column.clone(), pattern.clone());
                let pattern = Pattern::like(pattern).ok_or_else(no)?;
                let codes = self.codes(k, &pattern).ok_or_else(no)?;
                one_of(k, &codes)
            }
        })
    }

    fn column(&self, name: &str) -> Result<u16, Refused> {
        let at = self.columns.iter().position(|c| c.name == name);
        at.and_then(|k| u16::try_from(k).ok())
            .ok_or_else(|| Refused::NoColumn(name.to_owned()))
    }

    /// The codes of the texts that `pattern` matches, in order. `None` when the
    /// column has no codes.
    fn codes(&self, k: u16, pattern: &Pattern) -> Option<Vec<u32>> {
        let table = self.table.table(self.table.name())?;
        self.table.codes_matching(table, Col(k), pattern)
    }

    fn compare(&self, k: u16, op: Op, value: &str) -> Result<Filter, Refused> {
        let shape = &self.table.shape()[usize::from(k)];
        let no = || Refused::NoValue(shape.name.clone(), value.to_owned());
        match shape.col.encoding {
            LaneEncoding::Signed => {
                let v = value.parse().map_err(|_| no())?;
                Ok(signed(k, op, v))
            }
            LaneEncoding::Unsigned => {
                let v: i64 = value.parse().map_err(|_| no())?;
                Ok(unsigned(k, op, v))
            }
            LaneEncoding::EpochDays => {
                let v = parse_epoch_days(value).ok_or_else(no)?;
                Ok(unsigned(k, op, v.into()))
            }
            LaneEncoding::EpochSeconds => {
                let (whole, part) = value.split_once('.').unwrap_or((value, "0"));
                let v = parse_epoch_seconds(whole).ok_or_else(no)?;
                if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(no());
                }
                if part.bytes().all(|b| b == b'0') {
                    return Ok(unsigned(k, op, v.into()));
                }
                // It is between two seconds, and the lane has only whole ones.
                Ok(match op {
                    Op::Eq => never(k),
                    Op::Ne => always(k),
                    Op::Lt | Op::Le => unsigned(k, Op::Le, v.into()),
                    Op::Gt | Op::Ge => unsigned(k, Op::Gt, v.into()),
                })
            }
            LaneEncoding::Bool => {
                let v = match value {
                    "t" => 1,
                    "f" => 0,
                    _ => return Err(no()),
                };
                match op {
                    Op::Eq => Ok(Filter::cmp(Col(k), Cmp::EqU32(v))),
                    Op::Ne => Ok(Filter::cmp(Col(k), Cmp::NeU32(v))),
                    _ => Err(Refused::NoOrder(shape.name.clone())),
                }
            }
            LaneEncoding::TextCode => {
                let order = self.columns[usize::from(k)].order;
                let equality = matches!(op, Op::Eq | Op::Ne);
                if order == Order::Unknown || !order.is_ordered() && !equality {
                    return Err(Refused::NoOrder(shape.name.clone()));
                }
                if order.compare(value, value).is_none() {
                    return Err(no());
                }
                let every = Pattern::like("%").ok_or_else(no)?;
                let mut codes = self.codes(k, &every).ok_or_else(no)?;
                let mut unknown = false;
                codes.retain(|&code| {
                    let text = self.table.code_key(&shape.name, code);
                    let found = text.and_then(|text| order.compare(&text, value));
                    unknown |= found.is_none() && order.is_ordered();
                    // Without an order, those that are not equal do not compare.
                    found.map_or(op == Op::Ne, |found| op.holds(found))
                });
                if unknown {
                    return Err(Refused::NoOrder(shape.name.clone()));
                }
                Ok(one_of(k, &codes))
            }
        }
    }

    /// Keeps the rows with these ids, in this order, to be written out.
    pub fn select(
        &mut self,
        ids: &[u64],
    ) -> Result<SelectionRef, lance_graph_intake::IntakeRefusal> {
        self.table.select_keys_ref(ids)
    }
}

/// False for each value, and neither for NULL.
fn never(k: u16) -> Filter {
    Filter::and([always(k), Filter::negate(always(k))])
}

/// True for each value, and neither for NULL.
fn always(k: u16) -> Filter {
    let matched = Cmp::MatchU32 {
        pattern: 0,
        care: 0,
    };
    Filter::cmp(Col(k), matched)
}

fn signed(k: u16, op: Op, v: i64) -> Filter {
    let Ok(v) = i32::try_from(v) else {
        // Each value of the lane is on the same side of it.
        let holds = op.holds(0.cmp(&v));
        return if holds {
            every_signed(k)
        } else {
            none_signed(k)
        };
    };
    let cmp = match op {
        Op::Eq => Cmp::EqI32(v),
        Op::Ne => Cmp::NeI32(v),
        Op::Lt => Cmp::LtI32(v),
        Op::Le => Cmp::LeI32(v),
        Op::Gt => Cmp::GtI32(v),
        Op::Ge => Cmp::GeI32(v),
    };
    Filter::cmp(Col(k), cmp)
}

fn every_signed(k: u16) -> Filter {
    Filter::cmp(Col(k), Cmp::GeI32(i32::MIN))
}

fn none_signed(k: u16) -> Filter {
    Filter::cmp(Col(k), Cmp::LtI32(i32::MIN))
}

fn unsigned(k: u16, op: Op, v: i64) -> Filter {
    let Ok(v) = u32::try_from(v) else {
        let holds = op.holds(0.cmp(&v));
        return if holds { always(k) } else { never(k) };
    };
    match op {
        Op::Eq => Filter::cmp(Col(k), Cmp::EqU32(v)),
        Op::Ne => Filter::cmp(Col(k), Cmp::NeU32(v)),
        Op::Lt => below(k, v),
        Op::Ge => Filter::negate(below(k, v)),
        Op::Le => v.checked_add(1).map_or_else(|| always(k), |v| below(k, v)),
        Op::Gt => v
            .checked_add(1)
            .map_or_else(|| never(k), |v| Filter::negate(below(k, v))),
    }
}

/// `value < v` in an unsigned lane, for which there is no comparison: the value
/// has the bits of `v` up to one that is set there and not in the value. So it
/// is a match for each bit that is set.
fn below(k: u16, v: u32) -> Filter {
    let bits = (0..32).rev().filter(|bit| v >> bit & 1 == 1);
    let matches = bits.map(|bit| Cmp::MatchU32 {
        pattern: v ^ 1 << bit,
        care: u32::MAX << bit,
    });
    let any: Vec<Filter> = matches.map(|m| Filter::cmp(Col(k), m)).collect();
    if any.is_empty() {
        return never(k);
    }
    Filter::or(any)
}

/// The code is one of `codes`, which ascend: a match for each block of codes
/// that differ only in their last bits.
fn one_of(k: u16, codes: &[u32]) -> Filter {
    let mut any = Vec::new();
    let mut at = 0;
    while let Some(&first) = codes.get(at) {
        let mut size = 1;
        while first % (size * 2) == 0
            && codes
                .get(at + size as usize * 2 - 1)
                .is_some_and(|&last| last == first + size * 2 - 1)
        {
            size *= 2;
        }
        let block = Cmp::MatchU32 {
            pattern: first,
            care: !(size - 1),
        };
        any.push(Filter::cmp(Col(k), block));
        at += size as usize;
    }
    if any.is_empty() {
        any.push(Filter::cmp(Col(k), Cmp::EqU32(NO_CODE)));
    }
    Filter::or(any)
}
