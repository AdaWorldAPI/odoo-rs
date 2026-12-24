//! Invoices made here against the ones Odoo made of the same input.
//!
//! `scripts/oracle/record_invoices.py` created random invoices through Odoo's
//! ORM, changed them, and read every journal item and total back after each
//! step. The same steps here must give the same items in the same order and
//! the same totals, every amount to its last bit. `INVOICE_OBSERVED` points
//! the test at another recording.

use std::io::Read as _;
use std::rc::Rc;

use flate2::read::GzDecoder;
use od_invoice::{Change, Invoices};
use ruff_python_polyfill::{Date, Dict, Env, Value, R};
use serde_json::{json, Map, Value as Json};

/// The recorded value as a runtime value.
fn decode(v: &Json) -> Value {
    let all = |v: &Json| -> Vec<Value> { v.as_array().unwrap().iter().map(decode).collect() };
    let dict = |v: &Json| {
        let mut d = Dict::default();
        for pair in v.as_array().unwrap() {
            d.insert(decode(&pair[0]), decode(&pair[1])).unwrap();
        }
        d
    };
    match v {
        Json::Null => Value::None,
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => Value::Int(n.as_i64().unwrap()),
        Json::String(s) => Value::str(s.as_str()),
        Json::Array(_) => Value::list(all(v)),
        Json::Object(o) => {
            let (kind, body) = o.iter().next().unwrap();
            match kind.as_str() {
                "date" => Value::Date(Date::parse(body.as_str().unwrap()).unwrap()),
                "f" => Value::Float(body.as_str().unwrap().parse().unwrap()),
                "d" => Value::dict(dict(body)),
                "fd" => Value::FrozenDict(Rc::new(dict(body))),
                "t" => Value::tuple(all(body)),
                "m" | "ids" => {
                    let ids = v["ids"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|i| i.as_i64().unwrap())
                        .collect();
                    Value::records(v["m"].as_str().unwrap(), ids, Rc::new(Env::default()))
                }
                other => panic!("no such encoding: {other}"),
            }
        }
    }
}

/// A runtime value in the recorder's encoding.
fn encode(v: &Value) -> Json {
    let dict = |d: &Dict| {
        Json::Array(
            d.map
                .iter()
                .map(|(k, x)| json!([encode(&k.0), encode(x)]))
                .collect(),
        )
    };
    match v {
        Value::None => Json::Null,
        Value::Bool(b) => json!(b),
        Value::Int(i) => json!(i),
        Value::Str(s) => json!(&**s),
        Value::Float(f) => json!({ "f": ruff_python_polyfill::format::float_repr(*f) }),
        Value::Date(d) => json!({ "date": d.to_string() }),
        Value::List(l) => Json::Array(l.borrow().iter().map(encode).collect()),
        Value::Tuple(t) => json!({ "t": t.iter().map(encode).collect::<Vec<_>>() }),
        Value::Dict(d) => json!({ "d": dict(&d.borrow()) }),
        Value::FrozenDict(d) => json!({ "fd": dict(d) }),
        Value::Records(r) => json!({ "m": &*r.model, "ids": r.ids.to_vec() }),
        other => panic!("unexpected {other:?}"),
    }
}

fn values(fields: &Json) -> Value {
    let mut dict = Dict::default();
    for (name, value) in fields.as_object().unwrap() {
        dict.insert(Value::str(name.as_str()), decode(value))
            .unwrap();
    }
    Value::dict(dict)
}

fn read(invoices: &Invoices, model: &str, id: i64, like: &Json) -> R<Json> {
    let mut out = Map::new();
    for name in like.as_object().unwrap().keys() {
        out.insert(name.clone(), encode(&invoices.field(model, id, name)?));
    }
    Ok(Json::Object(out))
}

/// Where what is here first differs from what Odoo has.
fn difference(invoices: &Invoices, id: i64, odoo: &Json) -> R<Option<String>> {
    let lines = invoices.lines(id)?;
    let theirs = odoo["lines"].as_array().unwrap();
    // A many2many has no order of its own: read again, it comes in the order of
    // its model.
    let unordered = |name: &str, value: &Json| {
        let mut value = value.clone();
        if matches!(name, "tax_ids" | "tax_tag_ids") {
            value["ids"]
                .as_array_mut()
                .unwrap()
                .sort_by_key(Json::as_i64);
        }
        value
    };
    let of = |rust: &Json, odoo: &Json, what: &str| {
        let fields = odoo.as_object().unwrap();
        fields
            .iter()
            .find(|(name, value)| unordered(name, &rust[*name]) != unordered(name, value))
            .map(|(name, value)| format!("{what}.{name}: rust {} odoo {value}", rust[name]))
    };
    for (i, (line, theirs)) in lines.iter().zip(theirs).enumerate() {
        let ours = read(invoices, "account.move.line", *line, theirs)?;
        let what = format!("line {i} ({})", theirs["display_type"]);
        if let Some(found) = of(&ours, theirs, &what) {
            return Ok(Some(found));
        }
    }
    if lines.len() != theirs.len() {
        return Ok(Some(format!(
            "{} lines, odoo has {}",
            lines.len(),
            theirs.len()
        )));
    }
    Ok(of(
        &read(invoices, "account.move", id, &odoo["move"])?,
        &odoo["move"],
        "move",
    ))
}

struct Recording {
    head: Json,
    cases: Vec<Json>,
}

fn recording() -> Recording {
    let text = match std::env::var("INVOICE_OBSERVED") {
        Ok(path) => std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")),
        Err(_) => {
            let mut text = String::new();
            GzDecoder::new(&include_bytes!("fixtures/invoices.observed.ndjson.gz")[..])
                .read_to_string(&mut text)
                .unwrap();
            text
        }
    };
    let mut lines = text
        .lines()
        .map(|l| serde_json::from_str::<Json>(l).unwrap());
    Recording {
        head: lines.next().unwrap(),
        cases: lines.collect(),
    }
}

fn company(recording: &Recording, case: &Json) -> Invoices {
    let id = recording.head["company"].as_i64().unwrap();
    let minor = u8::try_from(recording.head["python"][1].as_u64().unwrap()).unwrap();
    let Value::Date(today) = decode(&recording.head["today"]) else {
        panic!("no day")
    };
    let invoices = Invoices::new(id, Some(today), minor).unwrap();
    for (model, rows) in recording.head["rows"].as_object().unwrap() {
        for (id, fields) in rows.as_object().unwrap() {
            for (name, value) in fields.as_object().unwrap() {
                invoices
                    .store
                    .load(model, id.parse().unwrap(), name, decode(value));
            }
        }
    }
    for pair in case["company"]["d"].as_array().unwrap() {
        invoices.store.load(
            "res.company",
            id,
            pair[0].as_str().unwrap(),
            decode(&pair[1]),
        );
    }
    invoices
}

/// Create the invoice and make its changes. The first difference, and how many
/// states agreed.
fn replay(recording: &Recording, case: &Json) -> (usize, Option<String>) {
    let invoices = company(recording, case);
    let mut agreed = 0;
    let mut run = || -> R<Option<String>> {
        let given: Vec<Rc<str>> = [
            "move_type",
            "partner_id",
            "invoice_date",
            "date",
            "currency_id",
            "invoice_payment_term_id",
            "invoice_cash_rounding_id",
            "ref",
            "payment_reference",
        ]
        .map(Rc::from)
        .into();
        let lines = case["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(values)
            .collect();
        let id = invoices.create(&values(&case["move"]), &given, lines)?;
        if let Some(found) = difference(&invoices, id, &case["output"])? {
            return Ok(Some(format!("created: {found}")));
        }
        agreed += 1;
        for (i, edit) in case["edits"].as_array().unwrap().iter().enumerate() {
            let Value::Records(own) = invoices.field("account.move", id, "invoice_line_ids")?
            else {
                unreachable!()
            };
            let changes = edit["lines"].as_array().unwrap().iter().map(|c| {
                let at = || own.ids[usize::try_from(c[1].as_u64().unwrap()).unwrap()];
                match c[0].as_str().unwrap() {
                    "create" => Change::Create(values(&c[2])),
                    "update" => Change::Update(at(), values(&c[2])),
                    _ => Change::Delete(at()),
                }
            });
            invoices.write(id, &values(&edit["move"]), changes.collect())?;
            if let Some(found) = difference(&invoices, id, &edit["output"])? {
                let what = json!({ "move": edit["move"], "lines": edit["lines"] }).to_string();
                return Ok(Some(format!(
                    "edit {i} {}: {found}",
                    what.chars().take(160).collect::<String>()
                )));
            }
            agreed += 1;
        }
        Ok(None)
    };
    let found = run().unwrap_or_else(|e| Some(e.to_string()));
    (agreed, found)
}

#[test]
fn nothing_can_be_done_after_a_change_that_failed() {
    let recording = recording();
    let invoices = company(&recording, &recording.cases[0]);
    let create = |given: Json| {
        invoices
            .create(&values(&given), &[], Vec::new())
            .unwrap_err()
    };
    assert_eq!(
        &*create(json!({ "no_such_field": 1 })).kind,
        "AttributeError"
    );
    assert_eq!(
        &*create(json!({})).message,
        "a change after one that failed"
    );
}

#[test]
fn a_line_of_another_invoice_is_left_alone() {
    let recording = recording();
    let case = &recording.cases[0];
    let line = || values(&case["lines"][0]);
    for change in [Change::Delete, |id| {
        Change::Update(id, Value::dict(Default::default()))
    }] {
        let invoices = company(&recording, case);
        let create = || {
            invoices
                .create(&values(&case["move"]), &[], vec![line()])
                .unwrap()
        };
        let (one, other) = (create(), create());
        let theirs = invoices.lines(other).unwrap()[0];
        let error = invoices
            .write(one, &values(&json!({})), vec![change(theirs)])
            .unwrap_err();
        assert_eq!(
            *error.message,
            format!("line {theirs} is not of move {one}")
        );
    }
}

#[test]
fn every_invoice_is_as_odoo_has_it() {
    let recording = recording();
    let mut agreed = 0;
    let mut failures = Vec::new();
    for (i, case) in recording.cases.iter().enumerate() {
        let (states, found) = replay(&recording, case);
        agreed += states;
        failures.extend(found.map(|f| format!("case {i} {}: {f}", case["move"]["move_type"])));
    }
    let states: usize = recording
        .cases
        .iter()
        .map(|c| 1 + c["edits"].as_array().unwrap().len())
        .sum();
    println!(
        "{agreed} of {states} states agree, {} invoices",
        recording.cases.len()
    );
    assert!(
        failures.is_empty(),
        "{} of {} invoices differ:\n{}",
        failures.len(),
        recording.cases.len(),
        failures[..failures.len().min(25)].join("\n")
    );
    assert_eq!(agreed, states);
}
