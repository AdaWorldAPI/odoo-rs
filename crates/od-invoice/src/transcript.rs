//! Actions as text, and what the database was asked in one: a run against
//! PostgreSQL can be recorded and done again without it.

use std::cell::RefCell;
use std::collections::VecDeque;

use od_orm::database::{Cell, Database, Failure, Rows};
use serde_json::{json, Value as Json};

use crate::buttons::Answer;
use crate::form::Fills;
use crate::{Action, Bank, Given, Line, Press, MOVE, PAYMENT};

fn id(of: &Json) -> Option<i32> {
    i32::try_from(of.as_i64()?).ok()
}

fn given(values: &Json) -> Option<Given> {
    let values = values.as_object()?.iter();
    Some(values.map(|(k, v)| (k.clone(), v.clone())).collect())
}

fn line(command: &Json) -> Option<Line> {
    Some(match command.get(0)?.as_str()? {
        "create" => Line::Create(given(command.get(1)?)?),
        "update" => Line::Update(id(command.get(1)?)?, given(command.get(2)?)?),
        "delete" => Line::Delete(id(command.get(1)?)?),
        _ => return None,
    })
}

impl Action {
    /// An action from a JSON array:
    ///
    /// - `[{"company": id}, {values}, [{line}, ...]]`: a new move.
    /// - `[id, {values}, [command, ...]]`: a change, with commands on its
    ///   invoice lines: `["create", {...}]`, `["update", id, {...}]` or
    ///   `["delete", id]`.
    /// - `["post", [ids]]`, and so `reset`, `cancel`, `unlink`, and of journal
    ///   items `reconcile` and `unreconcile`.
    /// - `["press", {"payment": id}, "action_post"]`: a button of the form of a payment.
    /// - `["press", id, "action_post"]`: a button of the form of a move, and with
    ///   `{"ignore_abnormal_amount": true}` or `{}` after it the window that asks
    ///   first is confirmed, with this box ticked or none. With
    ///   `{"steps": [{"amount": 5.0}], "does": "action_create_payments"}` the window of
    ///   a payment or of a credit note is filled in: what somebody changes there, one
    ///   after the other, and the method of the button that is pressed at the end, or
    ///   `null` where Odoo refused a change.
    /// - `["reverse", [ids], {values}, anew]` and `["pay", [ids], {values}]`,
    ///   with the values of the wizard.
    /// - `["send", id, {values}]`, with the values of the wizard.
    /// - `["form", {"company": id, "type": "out_invoice"}, [step, ...]]`: the form of a new
    ///   move is filled in and written; `["form", {"id": id, "type": "out_invoice"}, ...]`:
    ///   that of one that is there. The steps are [`form::Step`](crate::form::Step)'s.
    ///   With `"model": "account.payment"` and a `"context"` it is the form of that.
    /// - `["payment", {"company": id}, {values}]`: a new payment;
    ///   `["payment", [id], {values}]`: a change of one;
    ///   `["payment", [ids], "post"]`, and so `draft`, `validate`, `reject`,
    ///   `cancel` and `unlink`: a button on payments.
    /// - `["bank", what, {"company": id}, {values}]`: a new `transaction` or
    ///   `statement`; `["bank", what, [id], {values}]`: a change of one;
    ///   `["bank", what, [ids], "unlink"]`, and `"undo"` for what transactions
    ///   are reconciled with.
    pub fn parse(of: &Json) -> Option<Self> {
        let first = of.get(0)?;
        if first.as_str() == Some("bank") {
            let kind = match of.get(1)?.as_str()? {
                "transaction" => Bank::Transaction,
                "statement" => Bank::Statement,
                _ => return None,
            };
            return Self::parse_bank(kind, of.get(2)?, of.get(3)?);
        }
        if first.as_str() == Some("press") {
            let on = of.get(1)?;
            let payment = on.get("payment");
            return Some(Self::Button {
                on: if payment.is_some() { PAYMENT } else { MOVE },
                id: id(payment.unwrap_or(on))?,
                name: of.get(2)?.as_str()?.to_owned(),
                answer: match of.get(3) {
                    Some(Json::Object(of)) if of.contains_key("steps") => {
                        let steps = of["steps"].as_array()?.iter().map(given);
                        let steps = steps.collect::<Option<_>>()?;
                        // Without a method Odoo refused one of the changes.
                        Some(match of.get("does")?.as_str() {
                            Some(does) => Answer::Do(steps, does.to_owned()),
                            None => Answer::Change(steps),
                        })
                    }
                    Some(boxes @ Json::Object(_)) => Some(Answer::Boxes(given(boxes)?)),
                    // Odoo's refusal can stand there too.
                    _ => None,
                },
            });
        }
        if first.as_str() == Some("form") {
            let (of, steps) = (of.get(1)?, of.get(2)?);
            let (model, context) = match of.get("model") {
                Some(model) => (
                    crate::form::model(model.as_str()?)?,
                    of.get("context")?.clone(),
                ),
                None => (MOVE, crate::form::of_type(of.get("type")?.as_str()?)),
            };
            return Some(Self::Form {
                model,
                context,
                ids: of
                    .get("id")
                    .map(id)
                    .map_or(Some(Vec::new()), |id| Some(vec![id?]))?,
                company: of.get("company").map_or(Some(0), id)?,
                fills: Fills::Steps(serde_json::from_value(steps.clone()).ok()?),
            });
        }
        if first.as_str() == Some("send") {
            let (id, values) = (id(of.get(1)?)?, given(of.get(2)?)?);
            return Some(Self::Send { id, values });
        }
        if first.as_str() == Some("payment") {
            let (of, what) = (of.get(1)?, of.get(2)?);
            if let Some(company) = of.get("company") {
                let (company, values) = (id(company)?, given(what)?);
                return Some(Self::CreatePayment { company, values });
            }
            let ids = of.as_array()?.iter().map(id).collect::<Option<Vec<_>>>()?;
            let press = match what.as_str() {
                Some("post") => Press::Post,
                Some("draft") => Press::Draft,
                Some("validate") => Press::Validate,
                Some("reject") => Press::Reject,
                Some("cancel") => Press::Cancel,
                Some("unlink") => Press::Unlink,
                Some(_) => return None,
                None => {
                    let ([id], values) = (&ids[..], given(what)?) else {
                        return None;
                    };
                    return Some(Self::WritePayment { id: *id, values });
                }
            };
            return (!ids.is_empty()).then_some(Self::Payment(press, ids));
        }
        if let Some(step) = first.as_str() {
            let ids = of.get(1)?.as_array()?.iter().map(id);
            let ids: Vec<i32> = ids.collect::<Option<_>>()?;
            return match step {
                _ if ids.is_empty() => None,
                "post" => Some(Self::Post(ids)),
                "reset" => Some(Self::Reset(ids)),
                "cancel" => Some(Self::Cancel(ids)),
                "unlink" => Some(Self::Unlink(ids)),
                "reconcile" => Some(Self::Reconcile(ids)),
                "unreconcile" => Some(Self::Unreconcile(ids)),
                "pay" => Some(Self::Pay {
                    ids,
                    values: given(of.get(2)?)?,
                }),
                "reverse" => Some(Self::Reverse {
                    ids,
                    values: given(of.get(2)?)?,
                    anew: of.get(3)?.as_bool()?,
                }),
                _ => None,
            };
        }
        let (values, lines) = (given(of.get(1)?)?, of.get(2)?.as_array()?.iter());
        if let Some(company) = first.get("company") {
            return Some(Self::Create {
                company: id(company)?,
                values,
                lines: lines.map(given).collect::<Option<_>>()?,
            });
        }
        Some(Self::Write {
            id: id(first)?,
            values,
            lines: lines.map(line).collect::<Option<_>>()?,
        })
    }
}

impl Action {
    fn parse_bank(of: Bank, records: &Json, what: &Json) -> Option<Self> {
        if let Some(company) = records.get("company") {
            let (company, values) = (id(company)?, given(what)?);
            return Some(Self::CreateBank {
                of,
                company,
                values,
            });
        }
        let ids = records.as_array()?.iter().map(id);
        let ids: Vec<i32> = ids.collect::<Option<_>>()?;
        match (what.as_str(), &ids[..]) {
            (_, []) => None,
            (Some("unlink"), _) => Some(Self::UnlinkBank(of, ids)),
            (Some("undo"), _) if of == Bank::Transaction => Some(Self::UndoReconciliation(ids)),
            (None, [id]) => {
                let (id, values) = (*id, given(what)?);
                Some(Self::WriteBank { of, id, values })
            }
            _ => None,
        }
    }
}

fn cell_to(cell: &Cell) -> Json {
    match cell {
        Cell::Null => Json::Null,
        Cell::Bool(b) => json!(b),
        Cell::Int(i) => json!(i),
        Cell::Text(s) => json!(s),
        Cell::Float(x) if x.is_finite() => json!({ "float": x }),
        // JSON has no such number.
        Cell::Float(x) => json!({ "float": x.to_string() }),
        Cell::Date(s) => json!({ "date": s }),
        Cell::Json(value) => json!({ "json": value }),
        Cell::List(cells) => json!(cells.iter().map(cell_to).collect::<Vec<_>>()),
    }
}

fn cell_from(json: &Json) -> Option<Cell> {
    Some(match json {
        Json::Null => Cell::Null,
        Json::Bool(b) => Cell::Bool(*b),
        Json::Number(n) => Cell::Int(n.as_i64()?),
        Json::String(s) => Cell::Text(s.clone()),
        Json::Array(cells) => Cell::List(cells.iter().map(cell_from).collect::<Option<_>>()?),
        Json::Object(of) => {
            let (kind, value) = of.iter().next()?;
            match kind.as_str() {
                "float" => Cell::Float(match value {
                    Json::String(x) => x.parse().ok()?,
                    x => x.as_f64()?,
                }),
                "date" => Cell::Date(value.as_str()?.to_owned()),
                "json" => Cell::Json(value.clone()),
                _ => return None,
            }
        }
    })
}

/// A statement with its answer.
pub fn asked(sql: &str, answer: &Result<Rows, Failure>) -> Json {
    match answer {
        Err(e) => json!([sql, { "state": e.state, "message": e.message }]),
        Ok(rows) => {
            let cells = |row: &Vec<Cell>| json!(row.iter().map(cell_to).collect::<Vec<_>>());
            let rows_to = rows.rows.iter().map(cells).collect::<Vec<_>>();
            json!([sql, { "names": rows.names, "rows": rows_to }])
        }
    }
}

fn answer(json: &Json) -> Option<Result<Rows, Failure>> {
    if let Some(message) = json.get("message") {
        return Some(Err(Failure {
            state: json.get("state")?.as_str()?.to_owned(),
            message: message.as_str()?.to_owned(),
        }));
    }
    let names = json.get("names")?.as_array()?.iter();
    let rows = json.get("rows")?.as_array()?.iter();
    let row = |row: &Json| row.as_array()?.iter().map(cell_from).collect();
    Some(Ok(Rows {
        names: names
            .map(|n| n.as_str().map(str::to_owned))
            .collect::<Option<_>>()?,
        rows: rows.map(row).collect::<Option<_>>()?,
    }))
}

/// A database that knows the answers of one action, and is asked for them in
/// the same order and in the same words.
pub struct Replay {
    left: RefCell<VecDeque<(String, Result<Rows, Failure>)>>,
    has_files: bool,
}

impl Replay {
    /// From what [`asked`] made of each statement.
    /// `has_files` says whether the filestore was known in that run.
    pub fn new(statements: &[Json], has_files: bool) -> Option<Self> {
        let one = |of: &Json| Some((of.get(0)?.as_str()?.to_owned(), answer(of.get(1)?)?));
        Some(Self {
            left: RefCell::new(statements.iter().map(one).collect::<Option<_>>()?),
            has_files,
        })
    }

    /// How many statements were not asked for.
    pub fn left(&self) -> usize {
        self.left.borrow().len()
    }
}

impl Database for Replay {
    fn file(&self, name: &str) -> Result<Option<String>, Failure> {
        let rows = self.query(&crate::server::file_statement(name))?;
        Ok(crate::server::contents(&rows))
    }

    fn has_files(&self) -> bool {
        self.has_files
    }

    fn keep(&self, name: &str, contents: Option<&[u8]>) -> Result<(), Failure> {
        self.query(&crate::server::kept_statement(name, contents.is_some()))
            .map(|_| ())
    }

    fn query(&self, sql: &str) -> Result<Rows, Failure> {
        let next = self.left.borrow_mut().pop_front();
        let expected = match next {
            Some((expected, answer)) if expected == sql => return answer,
            Some((expected, _)) => expected,
            None => "nothing".to_owned(),
        };
        Err(Failure {
            state: String::new(),
            message: format!("asked\n{sql}\nwhere the transcript has\n{expected}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_float_that_json_does_not_have_is_read_back() {
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0, 0.1] {
            let text = cell_to(&Cell::Float(x)).to_string();
            let Some(Cell::Float(y)) = cell_from(&serde_json::from_str(&text).unwrap()) else {
                panic!("{text}")
            };
            assert!(
                x.to_bits() == y.to_bits() || x.is_nan() && y.is_nan(),
                "{text}"
            );
        }
    }
}
