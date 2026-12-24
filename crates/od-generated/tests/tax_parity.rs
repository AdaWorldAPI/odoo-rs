//! The generated tax engine against what Odoo computed.
//!
//! `scripts/oracle/record_tax.py` ran each document through Odoo's own tax
//! engine and recorded every intermediate structure. The generated Rust runs
//! the same calls over the same records and must produce the same structures:
//! the same keys in the same order, the same types, and every float to its
//! last bit. `TAX_OBSERVED` points the test at another recording.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io::Read as _;
use std::rc::Rc;

use flate2::read::GzDecoder;
use ruff_python_polyfill::{
    builtins, iter, methods, ops, Args, Ctx, Dict, Env, FieldType, Host, MemoryHost, Records,
    Value, R,
};
use serde_json::{json, Value as Json};

/// The recorded value as a runtime value.
fn decode(v: &Json, env: &Rc<Env>) -> Value {
    let all = |v: &Json| -> Vec<Value> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|x| decode(x, env))
            .collect()
    };
    let dict = |v: &Json| {
        let mut d = Dict::default();
        for pair in v.as_array().unwrap() {
            d.insert(decode(&pair[0], env), decode(&pair[1], env))
                .unwrap();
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
                    Value::records(v["m"].as_str().unwrap(), ids, Rc::clone(env))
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
        // A member of an `IntEnum`, as JSON has it.
        Value::Instance(i) if i.number.is_some() => json!(i.number),
        Value::Str(s) => json!(&**s),
        Value::Float(f) => json!({ "f": ruff_python_polyfill::format::float_repr(*f) }),
        Value::List(l) => Json::Array(l.borrow().iter().map(encode).collect()),
        Value::Tuple(t) => json!({ "t": t.iter().map(encode).collect::<Vec<_>>() }),
        Value::Dict(d) => json!({ "d": dict(&d.borrow()) }),
        Value::FrozenDict(d) => json!({ "fd": dict(d) }),
        Value::Records(r) => json!({ "m": &*r.model, "ids": r.ids.to_vec() }),
        Value::Set(s) => {
            let mut items: Vec<Json> = s.borrow().values().map(|v| encode(&v)).collect();
            items.sort_by_key(ToString::to_string);
            json!({ "s": items })
        }
        Value::Func(_) => json!({ "fn": true }),
        other => panic!("unexpected {other:?}"),
    }
}

/// Where two recordings first differ.
fn difference(path: &str, rust: &Json, odoo: &Json) -> Option<String> {
    match (rust, odoo) {
        (Json::Array(a), Json::Array(b)) if a.len() == b.len() => {
            a.iter().zip(b).enumerate().find_map(|(i, (x, y))| {
                // `[key, value]` pairs name themselves.
                let step = match (&y[0], a.len()) {
                    (Json::String(k), _) if y.as_array().is_some_and(|p| p.len() == 2) => k.clone(),
                    _ => i.to_string(),
                };
                difference(&format!("{path}/{step}"), x, y)
            })
        }
        (Json::Object(a), Json::Object(b)) if a.keys().eq(b.keys()) => {
            a.iter().find_map(|(k, x)| difference(path, x, &b[k]))
        }
        _ if rust == odoo => None,
        _ => {
            let short = |v: &Json| v.to_string().chars().take(300).collect::<String>();
            Some(format!("{path}: rust {} odoo {}", short(rust), short(odoo)))
        }
    }
}

/// The recorded rows, noting which fields the engine reads.
struct Recorded {
    memory: MemoryHost,
    read: RefCell<BTreeSet<String>>,
}

impl Host for Recorded {
    fn field_type(&self, model: &str, name: &str) -> Option<FieldType> {
        self.memory.field_type(model, name)
    }
    fn field(&self, ctx: &Ctx, record: &Records, name: &str) -> R {
        self.read
            .borrow_mut()
            .insert(format!("{}.{name}", record.model));
        self.memory.field(ctx, record, name)
    }
}

struct Oracle {
    host: Rc<Recorded>,
    ctx: Ctx,
    company: i64,
    tools: Json,
    cases: Vec<Json>,
}

fn oracle() -> Oracle {
    let text = match std::env::var("TAX_OBSERVED") {
        Ok(path) => std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")),
        Err(_) => {
            let mut text = String::new();
            GzDecoder::new(&include_bytes!("fixtures/tax.observed.ndjson.gz")[..])
                .read_to_string(&mut text)
                .unwrap();
            text
        }
    };
    let mut lines = text
        .lines()
        .map(|l| serde_json::from_str::<Json>(l).unwrap());
    let head = lines.next().unwrap();
    let env = Rc::new(Env::default());
    let mut memory = MemoryHost::default();
    for (model, fields) in head["types"].as_object().unwrap() {
        for (name, kind) in fields.as_object().unwrap() {
            let kind = match kind[0].as_str().unwrap() {
                "relation" => FieldType::Relation(kind[1].as_str().unwrap().into()),
                "int" => FieldType::Int,
                "float" => FieldType::Float,
                _ => FieldType::Scalar,
            };
            memory.define(model, name, kind);
        }
    }
    for (model, rows) in head["rows"].as_object().unwrap() {
        for (id, fields) in rows.as_object().unwrap() {
            for (name, value) in fields.as_object().unwrap() {
                memory.put(model, id.parse().unwrap(), name, decode(value, &env));
            }
        }
    }
    let host = Rc::new(Recorded {
        memory,
        read: RefCell::default(),
    });
    let minor = u8::try_from(head["python"][1].as_u64().unwrap()).unwrap();
    let ctx = Ctx::new(
        Rc::clone(&host) as Rc<dyn Host>,
        od_generated::METHODS,
        minor,
    )
    .with_classes(od_generated::CLASSES);
    Oracle {
        host,
        ctx,
        company: head["company"].as_i64().unwrap(),
        tools: head["tools"].clone(),
        cases: lines.collect(),
    }
}

/// The calls of `record_tax.py`'s `run`.
fn run(o: &Oracle, input: &Value) -> R<Vec<(&'static str, Json)>> {
    let ctx = &o.ctx;
    let get = |key: &str| ops::getitem(ctx, input, &Value::str(key));
    let env = Rc::new(Env::default());
    let company = Value::records("res.company", vec![o.company], Rc::clone(&env));
    o.host.memory.put(
        "res.company",
        o.company,
        "tax_calculation_rounding_method",
        get("method")?,
    );
    let taxes = Value::records("account.tax", Vec::new(), env);
    let taxes = ops::call_method(
        ctx,
        &taxes,
        "with_context",
        Args::new().star_kw(&get("context")?)?,
    )?;
    let call = |name, args| ops::call_method(ctx, &taxes, name, args);

    let base_lines = || -> R {
        let mut lines = Vec::new();
        for line in iter(&get("lines")?)?.collect()? {
            // The call may change what it is given; the recording stays.
            let line = builtins::call(ctx, "dict", Args::new().pos(line))?;
            let record = methods::call(ctx, &line, "pop", Args::new().pos(Value::str("record")))?;
            lines.push(call(
                "_prepare_base_line_for_taxes_computation",
                Args::new().pos(record).star_kw(&line)?,
            )?);
        }
        Ok(Value::list(lines))
    };
    let lines = base_lines()?;
    let base = || Args::new().pos(lines.clone()).pos(company.clone());
    call("_add_tax_details_in_base_lines", base())?;
    let raw = encode(&lines);
    call("_round_base_lines_tax_details", base())?;
    let rounded = encode(&lines);
    let caba = |args: Args| -> R<Args> {
        Ok(match get("caba_tags")? {
            Value::None => args,
            tags => args.kw("include_caba_tags", tags),
        })
    };
    call(
        "_add_accounting_data_in_base_lines_tax_details",
        caba(base())?,
    )?;
    let accounting = encode(&lines);
    let tax_lines = encode(&call("_prepare_tax_lines", base())?);
    let args = Args::new()
        .pos(lines.clone())
        .pos(get("currency")?)
        .pos(company.clone());
    let totals = encode(&call(
        "_get_tax_totals_summary",
        args.kw("cash_rounding", get("cash_rounding")?),
    )?);
    let mut exports = Vec::new();
    for line in iter(&lines)?.collect()? {
        exports.push(call(
            "_export_base_line_extra_tax_data",
            Args::new().pos(line),
        )?);
    }

    // The same document once its tax lines exist, some of them edited by hand.
    let again = base_lines()?;
    let mut tax_records = Vec::new();
    for line in iter(&get("edited")?)?.collect()? {
        tax_records.push(call(
            "_prepare_tax_line_for_taxes_computation",
            Args::new().pos(line),
        )?);
    }
    let base = || Args::new().pos(again.clone()).pos(company.clone());
    let edited = || base().kw("tax_lines", Value::list(tax_records.clone()));
    call("_add_tax_details_in_base_lines", base())?;
    call("_round_base_lines_tax_details", edited())?;
    let edited_rounded = encode(&again);
    call(
        "_add_accounting_data_in_base_lines_tax_details",
        caba(base())?,
    )?;
    let edited_tax_lines = encode(&call("_prepare_tax_lines", edited())?);
    Ok(vec![
        ("exports", encode(&Value::list(exports))),
        ("edited_rounded", edited_rounded),
        ("edited_tax_lines", edited_tax_lines),
        ("raw", raw),
        ("rounded", rounded),
        ("accounting", accounting),
        ("tax_lines", tax_lines),
        ("totals", totals),
    ])
}

#[test]
fn every_structure_odoo_computed_is_reproduced() {
    let o = oracle();
    let env = Rc::new(Env::default());
    let mut failures = Vec::new();
    let mut compared = 0;
    for (i, case) in o.cases.iter().enumerate() {
        match run(&o, &decode(&case["input"], &env)) {
            Err(e) => failures.push(format!("case {i}: {e}")),
            Ok(stages) => {
                let first = stages
                    .iter()
                    .find_map(|(stage, rust)| difference(stage, rust, &case["output"][*stage]));
                compared += stages.len();
                failures.extend(first.map(|d| format!("case {i}: {d}")));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n{}",
        failures.len(),
        o.cases.len(),
        failures[..failures.len().min(12)].join("\n")
    );
    assert_eq!(compared, o.cases.len() * 8);
    println!(
        "{} cases, {compared} structures, fields read: {:?}",
        o.cases.len(),
        o.host.read.borrow()
    );
}

#[test]
fn the_float_tools_agree_to_the_last_bit() {
    let o = oracle();
    let env = Rc::new(Env::default());
    let mut names = BTreeSet::new();
    for row in o.tools.as_array().unwrap() {
        let name = row[0].as_str().unwrap();
        let mut args = Args::new();
        for v in row[1].as_array().unwrap() {
            args = args.pos(decode(v, &env));
        }
        let args = args.star_kw(&decode(&row[2], &env)).unwrap();
        let rust = match name {
            "float_round" => od_generated::odoo_tools_float_utils__float_round(&o.ctx, args),
            "float_compare" => od_generated::odoo_tools_float_utils__float_compare(&o.ctx, args),
            "float_repr" => od_generated::odoo_tools_float_utils__float_repr(&o.ctx, args),
            other => panic!("no such tool: {other}"),
        };
        assert_eq!(rust.map(|v| encode(&v)).as_ref(), Ok(&row[3]), "{row}");
        names.insert(name);
    }
    assert_eq!(names.len(), 3);
}
