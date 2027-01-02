//! The rules of Odoo's ORM that the invoices of `od-invoice` depend on, each on
//! its own. The recordings there show that Odoo has them; these say which one
//! broke.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use od_orm::{Registry, Setup, Store};
use ruff_python_polyfill::{iter, ops, Args, Ctx, Dict, Env, Exc, Host, Method, Value, R};

const COLUMNS: &str = "model field type comodel inverse_name domain related compute store given digits currency_field company_dependent default inverse context depends relation precompute copy ondelete readonly search class own";

/// A box whose items add up: `twice` has no column, `text` depends on it, and
/// `size` is a method's result that a given value replaces.
const FIELDS: &[&str] = &[
    "model=box field=lines type=one2many comodel=item inverse_name=box_id store=1 copy=1",
    "model=box field=total type=float compute=_total store=1 depends=lines.qty",
    "model=box field=twice type=float compute=_twice depends=total",
    "model=box field=text type=char compute=_text store=1 depends=twice",
    "model=box field=size type=float compute=_size store=1 given=1 depends=total,count",
    "model=box field=count type=integer store=1 copy=1",
    "model=box field=early type=float compute=_nothing store=1 precompute=1",
    "model=box field=late type=float compute=_nothing store=1",
    r#"model=box field=digits type=float store=1 digits=2 own={"_digits":[16,2]}"#,
    "model=box field=split type=json store=1",
    "model=box field=owner type=char store=1 copy=1",
    "model=item field=box_id type=many2one comodel=box store=1 copy=1 ondelete=cascade",
    "model=item field=qty type=float store=1 copy=1",
    "model=item field=rank type=integer store=1",
    "model=item field=before type=float compute=_before store=1 precompute=1",
    "model=item field=among type=float compute=_among store=1 precompute=1",
    "model=item field=parts type=one2many comodel=part inverse_name=item_id",
    "model=item field=owner type=char related=box_id.owner",
    "model=part field=item_id type=many2one comodel=item store=1 ondelete=set_null",
    "model=part field=name type=char store=1",
    "model=part field=weight type=float compute=_weight store=1 depends=item_id.box_id.count",
    "model=box field=part type=char related=lines.parts.name",
    "model=box field=label type=char store=1 inverse=_label",
    r#"model=box field=hidden type=float compute=_hidden own={"compute_sudo":true}"#,
    "model=box field=shown type=float compute=_shown",
    "model=note field=title type=float compute=_title store=1 precompute=1",
    "model=note field=body type=float compute=_body store=1 precompute=1",
    "model=note field=read type=float compute=_read store=1",
    "model=wizard field=box type=many2one comodel=box store=1",
    "model=wizard field=factor type=float store=1",
    "model=wizard field=product type=float compute=_product store=1 depends=factor,box.total",
    "model=box field=shelf type=integer store=1",
    "model=part field=kept_in type=many2one comodel=box store=1",
    "model=part field=seen type=float compute=_seen store=1 depends=kept_in.shelf",
];

/// The table as the registry is exported.
fn table() -> String {
    let columns: Vec<&str> = COLUMNS.split(' ').collect();
    let rows = FIELDS.iter().map(|field| {
        let given: Vec<(&str, &str)> = field
            .split(' ')
            .map(|cell| cell.split_once('=').unwrap())
            .collect();
        assert!(
            given.iter().all(|(name, _)| columns.contains(name)),
            "{field}"
        );
        let cell = |column: &&str| {
            if *column == "class" {
                return common::class_of(given[2].1).to_owned();
            }
            given
                .iter()
                .find(|(name, _)| name == column)
                .map_or(String::new(), |(_, value)| {
                    value.replace('_', if *column == "ondelete" { " " } else { "_" })
                })
        };
        columns.iter().map(cell).collect::<Vec<_>>().join("\t")
    });
    std::iter::once(columns.join("\t"))
        .chain(rows)
        .collect::<Vec<_>>()
        .join("\n")
}

thread_local!(static RUN: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) });
// The parts that were weighed, in that order.
thread_local!(static WEIGHED: RefCell<Vec<i64>> = const { RefCell::new(Vec::new()) });

fn compute(ctx: &Ctx, args: &Args, field: &'static str, from: fn(&Ctx, &Value) -> R) -> R {
    RUN.with_borrow_mut(|run| run.push(field));
    let one = &args.pos[0];
    ops::setitem(ctx, one, Value::str(field), from(ctx, one)?)?;
    Ok(Value::None)
}

fn get(ctx: &Ctx, record: &Value, field: &str) -> R {
    ops::getitem(ctx, record, &Value::str(field))
}

fn number(value: &Value) -> f64 {
    match value {
        Value::Float(x) => *x,
        other => panic!("{other:?} is no float"),
    }
}

/// 1 when the record is computed as a superuser.
fn as_superuser(ctx: &Ctx, one: &Value) -> R {
    let su = ops::attr(ctx, &ops::attr(ctx, one, "env")?, "su")?;
    Ok(Value::Float(if su.truthy() { 1.0 } else { 0.0 }))
}

static METHODS: &[Method] = &[
    Method {
        model: "box",
        name: "_hidden",
        f: |ctx, args| compute(ctx, &args, "hidden", as_superuser),
    },
    Method {
        model: "box",
        name: "_no_large",
        f: |ctx, args| {
            let is = |field, limit| R::Ok(number(&get(ctx, &args.pos[0], field)?) > limit);
            if is("total", 100.0)? {
                return Err(Exc::new("odoo.exceptions.ValidationError", "too large"));
            }
            Ok(Value::None)
        },
    },
    Method {
        model: "box",
        name: "_nothing",
        f: |_, _| Ok(Value::None),
    },
    Method {
        model: "box",
        name: "_shown",
        f: |ctx, args| compute(ctx, &args, "shown", as_superuser),
    },
    Method {
        model: "box",
        name: "_size",
        f: |ctx, args| compute(ctx, &args, "size", |ctx, one| get(ctx, one, "total")),
    },
    Method {
        model: "box",
        name: "_text",
        f: |ctx, args| {
            compute(ctx, &args, "text", |ctx, one| {
                Ok(Value::str(format!("{}", number(&get(ctx, one, "twice")?))))
            })
        },
    },
    Method {
        model: "box",
        name: "_total",
        f: |ctx, args| {
            compute(ctx, &args, "total", |ctx, one| {
                let mut sum = 0.0;
                for line in iter(&get(ctx, one, "lines")?)?.collect()? {
                    sum += number(&get(ctx, &line, "qty")?);
                }
                Ok(Value::Float(sum))
            })
        },
    },
    Method {
        model: "box",
        name: "_twice",
        f: |ctx, args| {
            compute(ctx, &args, "twice", |ctx, one| {
                Ok(Value::Float(2.0 * number(&get(ctx, one, "total")?)))
            })
        },
    },
    Method {
        model: "item",
        name: "_among",
        // How many records the method is given at once.
        f: |ctx, args| {
            let Value::Records(items) = &args.pos[0] else {
                panic!("no records");
            };
            for id in items.ids.iter() {
                let one = Value::records("item", vec![*id], Rc::clone(&items.env));
                let among = Value::Float(items.ids.len() as f64);
                ops::setitem(ctx, &one, Value::str("among"), among)?;
            }
            Ok(Value::None)
        },
    },
    Method {
        model: "item",
        name: "_before",
        // How many lines the box has when this one is computed.
        f: |ctx, args| {
            compute(ctx, &args, "before", |ctx, one| {
                let lines = get(ctx, &get(ctx, one, "box_id")?, "lines")?;
                let Value::Records(lines) = &lines else {
                    panic!("no records");
                };
                Ok(Value::Float(lines.ids.len() as f64))
            })
        },
    },
    Method {
        model: "item",
        name: "_owner_of_its_box",
        f: |ctx, args| {
            let owner = get(ctx, &get(ctx, &args.pos[0], "box_id")?, "owner")?;
            match owner.py_eq(&Value::str("kept")) {
                true => Ok(Value::None),
                false => Err(Exc::new("odoo.exceptions.ValidationError", "not written")),
            }
        },
    },
    Method {
        model: "note",
        name: "_body",
        f: |ctx, args| compute(ctx, &args, "body", |_, _| Ok(Value::Float(2.0))),
    },
    Method {
        model: "note",
        name: "_complete",
        f: |ctx, args| {
            RUN.with_borrow_mut(|run| run.push("checked"));
            assert!((number(&get(ctx, &args.pos[0], "body")?) - 2.0).abs() < 0.1);
            Ok(Value::None)
        },
    },
    Method {
        model: "note",
        name: "_read",
        f: |ctx, args| compute(ctx, &args, "read", |_, _| Ok(Value::Float(3.0))),
    },
    Method {
        model: "note",
        name: "_title",
        f: |ctx, args| compute(ctx, &args, "title", |_, _| Ok(Value::Float(1.0))),
    },
    Method {
        model: "part",
        name: "_seen",
        f: |ctx, args| {
            let Value::Records(parts) = &args.pos[0] else {
                panic!("no records");
            };
            for id in parts.ids.iter() {
                WEIGHED.with_borrow_mut(|weighed| weighed.push(*id));
                let one = Value::records("part", vec![*id], Rc::clone(&parts.env));
                ops::setitem(ctx, &one, Value::str("seen"), Value::Float(1.0))?;
            }
            Ok(Value::None)
        },
    },
    Method {
        model: "part",
        name: "_weight",
        f: |ctx, args| {
            let Value::Records(parts) = &args.pos[0] else {
                panic!("no records");
            };
            for id in parts.ids.iter() {
                WEIGHED.with_borrow_mut(|weighed| weighed.push(*id));
                let one = Value::records("part", vec![*id], Rc::clone(&parts.env));
                ops::setitem(ctx, &one, Value::str("weight"), Value::Float(1.0))?;
            }
            Ok(Value::None)
        },
    },
    Method {
        model: "wizard",
        name: "_product",
        f: |ctx, args| {
            compute(ctx, &args, "product", |ctx, one| {
                let total = number(&get(ctx, &get(ctx, one, "box")?, "total")?);
                Ok(Value::Float(number(&get(ctx, one, "factor")?) * total))
            })
        },
    },
];

struct Boxes {
    store: Store,
    ctx: Ctx,
}

impl Boxes {
    /// Box 1 with items 1 and 2 of 3 and 4, everything computed.
    fn new() -> Self {
        let registry = Registry::parse(
            &table(),
            "model\torder\ttransient\nbox\tid\t\nitem\trank, id\t\npart\tid\t\nnote\tid\t\nwizard\tid\t1\n",
            "model\tmethod\tfields\nbox\t_no_large\tcount,total\nitem\t_owner_of_its_box\towner\nnote\t_complete\tbody,title\n",
            "model\tmethod\n",
        )
        .unwrap();
        let store = Store::new(Setup {
            registry: registry.into(),
            // A paragraph stands for what a template renders.
            clean: Some(|_, _, text| text.starts_with("<p>").then(|| text.to_owned())),
            answers: [
                (
                    "_label",
                    (|_, _, _, _| panic!("the answer of another model")) as od_orm::Answer,
                ),
                ("box._label", |store, ctx, boxes, _| {
                    store.write(
                        ctx,
                        "box",
                        boxes.ids[0],
                        &dict([("owner", Value::str("labelled"))]),
                        &boxes.env,
                    )?;
                    Ok(Value::None)
                }),
            ]
            .into(),
            ..Setup::default()
        });
        for (field, value) in [("total", 7.0), ("size", 7.0)] {
            store.load("box", 1, field, Value::Float(value));
        }
        store.load("box", 1, "text", Value::str("14"));
        for (id, qty) in [(1, 3.0), (2, 4.0)] {
            store.load("item", id, "qty", Value::Float(qty));
            store.load("item", id, "rank", Value::Int(10 - id));
            store.load("item", id, "box_id", Self::of("box", 1));
        }
        RUN.with_borrow_mut(Vec::clear);
        let ctx = Ctx::new(store.host(), METHODS, 12).with_classes(od_generated::CLASSES);
        Self { store, ctx }
    }

    fn of(model: &str, id: i64) -> Value {
        Value::records(model, vec![id], common::root())
    }

    fn read(&self, field: &str) -> R {
        get(&self.ctx, &Self::of("box", 1), field)
    }

    fn write(&self, model: &str, id: i64, field: &str, value: Value) {
        self.store
            .write(
                &self.ctx,
                model,
                id,
                &dict([(field, value)]),
                &common::root(),
            )
            .unwrap();
    }

    /// The fields computed since the last call.
    fn ran(&self) -> Vec<&'static str> {
        RUN.with_borrow_mut(std::mem::take)
    }
}

fn dict<const N: usize>(items: [(&str, Value); N]) -> Value {
    let mut dict = Dict::default();
    for (key, value) in items {
        dict.insert(Value::str(key), value).unwrap();
    }
    Value::dict(dict)
}

#[track_caller]
fn refused(result: R, what: &str) {
    let error: Exc = result.unwrap_err();
    assert!(error.to_string().contains(what), "{error}");
}

#[test]
fn a_change_reaches_what_depends_on_it_through_a_field_nobody_read() {
    let boxes = Boxes::new();
    boxes.write("item", 1, "qty", Value::Float(5.0));
    assert_eq!(
        boxes.ran(),
        [""; 0],
        "nothing is computed before it is read"
    );
    assert!(boxes.read("text").unwrap().py_eq(&Value::str("18")));
    assert_eq!(boxes.ran(), ["text", "twice", "total"]);
}

/// In the order the fields are declared in, not that of their names. What is
/// not computed before waits until it is read.
#[test]
fn a_record_is_checked_once_its_first_values_are_computed() {
    let boxes = Boxes::new();
    let note = Value::records("note", Vec::new(), common::root());
    let values = Args::new().pos(dict([]));
    let note = ops::call_method(&boxes.ctx, &note, "create", values).unwrap();
    assert_eq!(boxes.ran(), ["title", "body", "checked"]);
    get(&boxes.ctx, &note, "read").unwrap();
    assert_eq!(boxes.ran(), ["read"]);
}

#[test]
fn what_is_current_is_not_computed_again() {
    let boxes = Boxes::new();
    boxes.write("box", 1, "owner", Value::str("me"));
    for field in ["total", "text", "size"] {
        boxes.read(field).unwrap();
    }
    // `twice` has no column, so it had no value; computing it changes nothing.
    boxes.read("twice").unwrap();
    boxes.read("text").unwrap();
    assert_eq!(boxes.ran(), ["twice"]);
}

#[test]
fn a_value_written_again_is_still_a_change() {
    let boxes = Boxes::new();
    boxes.write("box", 1, "total", Value::Float(7.0));
    boxes.read("text").unwrap();
    assert_eq!(boxes.ran(), ["text", "twice"]);
    // The box of an item is the items of the box.
    boxes.write("item", 1, "box_id", Boxes::of("box", 1));
    boxes.read("total").unwrap();
    assert_eq!(boxes.ran(), ["total"]);
}

#[test]
fn a_field_is_computed_on_request_without_what_depends_on_it() {
    let boxes = Boxes::new();
    let env = common::root();
    let field = Value::Field(Rc::new(("box".into(), "total".into())));
    let request = boxes.store.env_attr(&env, "add_to_compute").unwrap();
    ruff_python_polyfill::call::call(
        &boxes.ctx,
        &request,
        Args::new().pos(field).pos(Boxes::of("box", 1)),
    )
    .unwrap();
    for field in ["text", "size", "total"] {
        boxes.read(field).unwrap();
    }
    assert_eq!(boxes.ran(), ["total"]);
}

#[test]
fn a_protected_value_survives_changes() {
    let boxes = Boxes::new();
    let held = boxes.store.protecting("box", &[1], &["size".into()], || {
        boxes.write("item", 1, "qty", Value::Float(5.0));
        boxes.read("size")
    });
    assert_eq!(number(&held.unwrap()), 7.0);
    assert_eq!(
        number(&boxes.read("size").unwrap()),
        7.0,
        "it was held when the change came"
    );
    boxes.write("item", 1, "qty", Value::Float(6.0));
    assert_eq!(number(&boxes.read("size").unwrap()), 10.0);
}

#[test]
fn a_transaction_ends_with_what_the_columns_give_back() {
    let boxes = Boxes::new();
    // What is assigned is read as a zero without a sign.
    boxes.write("box", 1, "digits", Value::Float(-0.001));
    assert!(number(&boxes.read("digits").unwrap()).is_sign_positive());
    boxes.store.load("box", 1, "digits", Value::Float(-0.0));
    boxes.store.load("item", 1, "qty", Value::Float(-0.0));
    boxes.write(
        "box",
        1,
        "split",
        dict([
            ("10", Value::Float(1.0)),
            ("9", Value::Float(-0.0)),
            ("2", Value::Float(2.0)),
        ]),
    );
    boxes.store.settle(&boxes.ctx, "box").unwrap();
    // `numeric` has no negative zero, a double keeps its sign.
    assert!(number(&boxes.read("digits").unwrap()).is_sign_positive());
    assert!(number(&get(&boxes.ctx, &Boxes::of("item", 1), "qty").unwrap()).is_sign_negative());
    let Value::Dict(split) = boxes.read("split").unwrap() else {
        panic!("no dict")
    };
    let split: Vec<String> = split
        .borrow()
        .map
        .iter()
        .map(|(k, v)| format!("{:?} {:?}", k.0, v))
        .collect();
    assert_eq!(split, [r"'2' 2.0", r"'9' 0.0", r"'10' 1.0"]);
}

/// Odoo tells what depends on a change once for all the records of a `write`,
/// and where no field reads a relation back it searches for those that it
/// leads from, by id: the parts kept in two boxes are due in the order of
/// their ids, not box by box.
#[test]
fn what_depends_on_several_records_is_searched_for_once() {
    let boxes = Boxes::new();
    for (part, of) in [(3, 2), (5, 1), (7, 2)] {
        boxes
            .store
            .load("part", part, "kept_in", Boxes::of("box", of));
        boxes.store.load("part", part, "seen", Value::Float(0.0));
    }
    boxes.store.load("box", 1, "shelf", Value::Int(0));
    boxes.store.load("box", 2, "shelf", Value::Int(0));
    WEIGHED.with_borrow_mut(Vec::clear);
    let both = Value::records("box", vec![1, 2], common::root());
    let values = Args::new().pos(dict([("shelf", Value::Int(4))]));
    ops::call_method(&boxes.ctx, &both, "write", values).unwrap();
    get(&boxes.ctx, &Boxes::of("part", 7), "seen").unwrap();
    assert_eq!(WEIGHED.with_borrow(Clone::clone), [7, 3, 5]);
}

/// Odoo's cache keeps the value it has when it is given one that is equal, so
/// an object that is written again with its keys in another order stays as it
/// was, and one with another value replaces it.
#[test]
fn an_equal_object_does_not_replace_the_one_that_is_there() {
    let boxes = Boxes::new();
    let keys = || {
        let Value::Dict(split) = boxes.read("split").unwrap() else {
            panic!("no dict")
        };
        let split = split.borrow();
        let keys = split.map.keys().map(|k| format!("{:?}", k.0));
        keys.collect::<Vec<_>>().join(" ")
    };
    let of = |first: &str, second: &str, last: f64| {
        dict([(first, Value::Float(1.0)), (second, Value::Float(last))])
    };
    boxes.write("box", 1, "split", of("b", "a", 2.0));
    assert_eq!(keys(), "'b' 'a'");
    boxes.write("box", 1, "split", of("a", "b", 2.0).clone());
    assert_eq!(keys(), "'a' 'b'", "another value: a is 1 now");
    boxes.write(
        "box",
        1,
        "split",
        dict([("b", Value::Float(2.0)), ("a", Value::Float(1.0))]),
    );
    assert_eq!(
        keys(),
        "'a' 'b'",
        "the same value with its keys the other way round"
    );
}

#[test]
fn a_flush_leaves_what_is_held() {
    let boxes = Boxes::new();
    boxes.write("item", 1, "qty", Value::Float(5.0));
    let held = boxes.store.protecting("box", &[1], &["size".into()], || {
        boxes.store.settle(&boxes.ctx, "box")?;
        boxes.read("size")
    });
    assert_eq!(number(&held.unwrap()), 7.0);
    assert_eq!(number(&boxes.read("size").unwrap()), 9.0);
}

#[test]
fn a_one2many_is_in_the_order_of_its_model() {
    let boxes = Boxes::new();
    let Value::Records(lines) = boxes.read("lines").unwrap() else {
        panic!("no records")
    };
    assert_eq!(*lines.ids, [2, 1]);
}

#[test]
fn a_related_field_follows_the_first_record_of_each_relation() {
    let boxes = Boxes::new();
    boxes.store.load("part", 1, "item_id", Boxes::of("item", 1));
    boxes
        .store
        .load("part", 1, "name", Value::str("of the second item"));
    assert!(!boxes.read("part").unwrap().truthy());
    boxes.store.load("part", 2, "item_id", Boxes::of("item", 2));
    boxes
        .store
        .load("part", 2, "name", Value::str("of the first item"));
    assert!(boxes
        .read("part")
        .unwrap()
        .py_eq(&Value::str("of the first item")));
}

#[test]
fn a_record_that_is_not_stored_follows_the_same_rules() {
    let boxes = Boxes::new();
    let none = Value::records("box", Vec::new(), common::root());
    let given = dict([("total", Value::Float(7.0))]);
    let new = ops::call_method(&boxes.ctx, &none, "new", Args::new().pos(given)).unwrap();
    assert_eq!(number(&get(&boxes.ctx, &new, "twice").unwrap()), 14.0);
    let Value::Records(r) = &new else {
        panic!("no record")
    };
    boxes.write("box", r.ids[0], "total", Value::Float(9.0));
    assert_eq!(number(&get(&boxes.ctx, &new, "twice").unwrap()), 18.0);
    let exists = |of: &Value| {
        ops::call_method(&boxes.ctx, of, "exists", Args::new())
            .unwrap()
            .truthy()
    };
    assert!(exists(&new));
    assert!(!exists(&Boxes::of("box", 99)));
}

#[test]
fn an_inverse_is_answered_for_its_model_first() {
    let boxes = Boxes::new();
    boxes.write("box", 1, "label", Value::str("x"));
    assert!(boxes.read("owner").unwrap().py_eq(&Value::str("labelled")));
}

#[test]
fn what_is_not_known_is_refused() {
    let boxes = Boxes::new();
    refused(boxes.read("owner"), "box(1).owner is not loaded");
    refused(boxes.read("colour"), "no attribute 'colour'");
    refused(
        get(&boxes.ctx, &Boxes::of("box", 2), "total"),
        "box(2) is not loaded",
    );
    let mut context = Dict::default();
    context
        .insert(Value::str("bin_size"), Value::Bool(true))
        .unwrap();
    let sizes = Rc::new(Env {
        context: Rc::new(context),
        ..Env::default()
    });
    refused(
        get(&boxes.ctx, &Value::records("box", vec![1], sizes), "total"),
        "sizes",
    );
}

#[test]
fn a_deletion_clears_the_record_and_keeps_its_place() {
    let boxes = Boxes::new();
    let next = boxes.store.next_id();
    ops::call_method(&boxes.ctx, &Boxes::of("item", 2), "unlink", Args::new()).unwrap();
    assert_eq!(boxes.store.ids("item"), [1]);
    assert_eq!(boxes.store.is_null("item", 2, "qty"), None, "not even NULL");
    refused(
        get(&boxes.ctx, &Boxes::of("item", 2), "qty"),
        "item(2) is not loaded",
    );
    assert_eq!(number(&boxes.read("total").unwrap()), 3.0);
    // What is written to it goes nowhere, and no other record gets its id.
    boxes.write("item", 2, "rank", Value::Int(1));
    assert_eq!(boxes.store.ids("item"), [1]);
    assert_eq!(boxes.store.begin("item"), next);
    boxes.store.load("item", 2, "qty", Value::Float(1.0));
    assert!(!boxes.store.has("item", 2, "rank"), "its value is zero too");

    // The same for one that was never stored.
    let none = Value::records("box", Vec::new(), common::root());
    let new = || {
        let given = Args::new().pos(dict([("owner", Value::str("me"))]));
        match ops::call_method(&boxes.ctx, &none, "new", given).unwrap() {
            Value::Records(r) => r.ids[0],
            other => panic!("{other:?}"),
        }
    };
    let first = new();
    boxes.store.forget_new("box");
    assert!(!boxes.store.has("box", first, "owner"));
    assert_eq!(new(), first - 1);
}

#[test]
fn null_reads_as_zero_and_is_none() {
    let boxes = Boxes::new();
    let null = |field| boxes.store.is_null("box", 1, field);
    boxes.store.load_null("box", 1, "digits");
    boxes.store.load("box", 1, "owner", Value::Bool(false));
    assert_eq!(number(&boxes.read("digits").unwrap()), 0.0);
    assert!(matches!(boxes.read("owner").unwrap(), Value::Bool(false)));
    assert_eq!([null("digits"), null("owner")], [Some(true); 2]);
    boxes.write("box", 1, "digits", Value::Float(0.0));
    boxes.write("box", 1, "owner", Value::str(""));
    assert_eq!([null("digits"), null("owner")], [Some(false); 2]);
    // Of what has no value nothing is known.
    assert_eq!(null("split"), None);
}

#[test]
fn a_zero_in_place_of_null_is_a_change() {
    let boxes = Boxes::new();
    // NULL is kept as 0 as well: only its presence differs.
    boxes.store.load_null("box", 1, "count");
    let one = Boxes::of("box", 1);
    // An assignment is a `write`, which marks what depends on the field whatever it had.
    let assign = || {
        ops::setitem(&boxes.ctx, &one, Value::str("count"), Value::Int(0)).unwrap();
        boxes.read("size").unwrap();
        boxes.ran()
    };
    assert_eq!(assign(), ["size"]);
    assert_eq!(boxes.store.is_null("box", 1, "count"), Some(false));
    assert_eq!(assign(), ["size"]);
}

#[test]
fn null_comes_last_in_an_order() {
    let boxes = Boxes::new();
    // It reads as 0, which would come first.
    boxes.store.load_null("item", 2, "rank");
    let Value::Records(lines) = boxes.read("lines").unwrap() else {
        panic!("no records")
    };
    assert_eq!(*lines.ids, [1, 2]);
}

#[test]
fn a_constraint_is_checked_after_a_change_of_its_fields() {
    let boxes = Boxes::new();
    let env = common::root();
    let write = |model, id, field, value| {
        let values = dict([(field, value)]);
        boxes.store.write(&boxes.ctx, model, id, &values, &env)
    };
    let refused = |result: R<()>| result.unwrap_err().to_string().contains("too large");
    assert!(refused(write("box", 1, "total", Value::Float(101.0))));
    // It is not asked when another field changes.
    write("box", 1, "owner", Value::str("me")).unwrap();
    assert!(refused(write("box", 1, "count", Value::Int(1))));
    // A computed value is checked where it is computed.
    write("box", 1, "total", Value::Float(1.0)).unwrap();
    write("item", 1, "qty", Value::Float(200.0)).unwrap();
    // Whoever catches that and reads again is told again: it stays due.
    for _ in 0..2 {
        let read = boxes.read("total").unwrap_err();
        assert!(read.to_string().contains("too large"), "{read}");
    }
    write("item", 1, "qty", Value::Float(1.0)).unwrap();
    boxes.read("total").unwrap();
}

#[test]
fn what_a_new_record_has_unassigned_depends_on_when_it_is_computed() {
    let boxes = Boxes::new();
    let id = boxes.store.begin("box");
    let read = |field| {
        let value = get(&boxes.ctx, &Boxes::of("box", id), field).unwrap();
        assert_eq!(number(&value), 0.0);
        boxes.store.is_null("box", id, field)
    };
    // Before it is stored, so it is stored as the zero it reads as.
    assert_eq!(read("early"), Some(false));
    // Afterwards: what no method assigned stays without a value.
    assert_eq!(read("late"), Some(true));
}

/// Odoo computes what new records are stored with before it stores the first
/// of them, so none of them sees another among the lines of its box.
#[test]
fn what_new_records_are_stored_with_is_computed_before_any_is_there() {
    let boxes = Boxes::new();
    let lines = get(&boxes.ctx, &Boxes::of("box", 1), "lines").unwrap();
    let Value::Records(lines) = &lines else {
        panic!("no records");
    };
    let had = lines.ids.len() as f64;
    let item = Value::records("item", Vec::new(), common::root());
    let of_box = || dict([("box_id", Value::Int(1))]);
    let values = Args::new().pos(Value::list(vec![of_box(), of_box()]));
    let made = ops::call_method(&boxes.ctx, &item, "create", values).unwrap();
    let Value::Records(made) = &made else {
        panic!("no records");
    };
    assert_eq!(made.ids.len(), 2);
    for id in made.ids.iter() {
        let before = get(&boxes.ctx, &Boxes::of("item", *id), "before").unwrap();
        assert_eq!(number(&before), had, "item {id}");
        // And a method computes it on all of them at once.
        let among = get(&boxes.ctx, &Boxes::of("item", *id), "among").unwrap();
        assert_eq!(number(&among), 2.0, "item {id}");
    }
}

#[test]
fn a_copy_takes_over_what_is_copied() {
    let boxes = Boxes::new();
    boxes.store.load("box", 1, "count", Value::Int(3));
    boxes.store.load("box", 1, "owner", Value::str("me"));
    let call = |of: &Value, name, args| ops::call_method(&boxes.ctx, of, name, args).unwrap();
    let default = Args::new().pos(dict([("owner", Value::str("you"))]));
    // The lines in the order of their ids, which is not that of the model.
    let data = call(&Boxes::of("box", 1), "copy_data", default);
    let line = |qty| {
        let line = dict([("box_id", Value::Int(1)), ("qty", Value::Float(qty))]);
        Value::tuple(vec![Value::Int(0), Value::Int(0), line])
    };
    let expected = dict([
        ("owner", Value::str("you")),
        ("count", Value::Int(3)),
        ("lines", Value::list(vec![line(3.0), line(4.0)])),
    ]);
    assert!(data.py_eq(&Value::list(vec![expected])), "{data:?}");

    let copy = call(&Boxes::of("item", 1), "copy", Args::new());
    let read = |field| get(&boxes.ctx, &copy, field).unwrap();
    assert_eq!((number(&read("qty")), read("rank").truthy()), (3.0, false));
    assert_eq!(number(&boxes.read("total").unwrap()), 10.0);

    // The lines are copied with it, and are its own.
    let whole = call(&Boxes::of("box", 1), "copy", Args::new());
    let lines = get(&boxes.ctx, &whole, "lines").unwrap();
    assert_eq!(iter(&lines).unwrap().collect().unwrap().len(), 3);
    assert_eq!(number(&get(&boxes.ctx, &whole, "total").unwrap()), 10.0);
    assert_eq!(number(&boxes.read("total").unwrap()), 10.0);
}

#[test]
fn a_deletion_does_what_the_foreign_key_says() {
    let boxes = Boxes::new();
    boxes.store.load("part", 1, "item_id", Boxes::of("item", 1));
    boxes.store.load("part", 2, "item_id", Boxes::of("item", 2));
    let delete =
        |model, id| ops::call_method(&boxes.ctx, &Boxes::of(model, id), "unlink", Args::new());
    delete("item", 1).unwrap();
    assert_eq!(boxes.store.is_null("part", 1, "item_id"), Some(true));
    assert_eq!(boxes.store.is_null("part", 2, "item_id"), Some(false));
    // PostgreSQL would delete the items too, which nothing here does.
    refused(delete("box", 1), "deleting what item(2).box_id leads to");
    assert_eq!(boxes.store.ids("box"), [1]);
}

/// What a wizard computed changes with the wizard, not with the records that it
/// is about.
#[test]
fn a_wizard_keeps_what_it_computed_of_other_records() {
    let boxes = Boxes::new();
    let wizard = Boxes::of("wizard", 1);
    let product = || number(&get(&boxes.ctx, &wizard, "product").unwrap());
    for (field, value) in [
        ("box", Boxes::of("box", 1)),
        ("factor", Value::Float(2.0)),
        ("product", Value::Float(14.0)),
    ] {
        boxes.store.load("wizard", 1, field, value);
    }
    boxes.write("item", 1, "qty", Value::Float(5.0));
    assert_eq!(product(), 14.0);
    boxes.write("wizard", 1, "factor", Value::Float(3.0));
    assert_eq!(product(), 27.0);
}

/// The commands for a list, as `One2many.write_real` does them.
#[test]
fn lines_are_linked_and_taken_away() {
    let boxes = Boxes::new();
    for (id, item) in [(1, 1), (2, 1), (3, 2)] {
        boxes
            .store
            .load("part", id, "item_id", Boxes::of("item", item));
    }
    let command = |parts: Vec<Value>| Value::list(vec![Value::tuple(parts)]);
    let int = Value::Int;
    let lines_after = |model: &str, id, list: &str, command: Value| {
        let of = Boxes::of(model, id);
        let values = Args::new().pos(dict([(list, command)]));
        ops::call_method(&boxes.ctx, &of, "write", values).unwrap();
        ruff_python_polyfill::format::repr(&get(&boxes.ctx, &of, list).unwrap())
    };
    let set = command(vec![int(6), int(0), Value::list(vec![int(3), int(2)])]);
    assert_eq!(lines_after("item", 1, "parts", set), "part(2, 3)");
    let first = get(&boxes.ctx, &Boxes::of("part", 1), "item_id").unwrap();
    assert!(!first.truthy(), "{first:?}");
    let link = command(vec![int(4), int(1), int(0)]);
    assert_eq!(lines_after("item", 2, "parts", link), "part(1,)");
    let unlink = command(vec![int(3), int(1), int(0)]);
    assert_eq!(lines_after("item", 2, "parts", unlink), "part()");
    // An item is nothing without its box.
    let unlink = command(vec![int(3), int(2), int(0)]);
    assert_eq!(lines_after("box", 1, "lines", unlink), "item(1,)");
    assert_eq!(
        lines_after("box", 1, "lines", command(vec![int(5)])),
        "item()"
    );
}

#[test]
fn a_many2one_takes_one_record_of_its_model() {
    let boxes = Boxes::new();
    let item = Boxes::of("item", 1);
    for (value, what) in [
        (
            Value::records("box", vec![1, 2], common::root()),
            "box(1, 2)",
        ),
        (Boxes::of("part", 1), "part(1,)"),
    ] {
        let set = ops::setitem(&boxes.ctx, &item, Value::str("box_id"), value);
        let what = format!("Wrong value for item.box_id: {what}");
        refused(set.map(|()| Value::None), &what);
    }
}

/// A related field that can be written is written where it comes from, by every
/// way in, and is checked when it is there.
#[test]
fn a_written_related_field_goes_on_and_is_checked_after() {
    let boxes = Boxes::new();
    let item = Boxes::of("item", 1);
    let values = Args::new().pos(dict([("owner", Value::str("kept"))]));
    ops::call_method(&boxes.ctx, &item, "write", values).unwrap();
    assert!(boxes.read("owner").unwrap().py_eq(&Value::str("kept")));
    // What the check refuses is refused once it is written, too.
    let env = common::root();
    let other = dict([("owner", Value::str("other"))]);
    let refused_ = boxes.store.write(&boxes.ctx, "item", 2, &other, &env);
    refused(refused_.map(|()| Value::None), "not written");
    assert!(boxes.read("owner").unwrap().py_eq(&Value::str("other")));
}

/// A field that says `compute_sudo` is computed as a superuser, whoever reads
/// it, and a model is in an environment when the registry has it.
#[test]
fn a_field_is_computed_as_who_it_says() {
    let boxes = Boxes::new();
    let user = Rc::new(Env::default());
    let read = |field| {
        let one = Value::records("box", vec![1], Rc::clone(&user));
        number(&get(&boxes.ctx, &one, field).unwrap())
    };
    assert_eq!((read("hidden"), read("shown")), (1.0, 0.0));
    let env = Value::Env(Rc::clone(&user));
    let has = |model| ops::contains(&boxes.ctx, &env, &Value::str(model)).unwrap();
    assert!(has("box") && !has("crate"));
}

/// A text with markup is taken as it is only when it is clean: what Odoo would
/// make of any other is lxml's to say.
#[test]
fn a_text_with_markup_is_taken_when_it_is_clean() {
    let boxes = Boxes::new();
    let convert = |text: &str| {
        let args = Args::new()
            .pos(Value::str(text))
            .pos(Boxes::of("box", 1))
            .pos(Value::Bool(true));
        (boxes.store.host()).field_call(&boxes.ctx, "box", "owner", "_convert", args)
    };
    assert!(convert("<p>Net 30</p>")
        .unwrap()
        .py_eq(&Value::str("<p>Net 30</p>")));
    refused(convert("<div>Net 30</div>"), "_convert");
    refused(convert("Net 30"), "_convert");
}

/// What a change leads back to is come to relation by relation, as Odoo comes
/// to it: the parts of the first item of a box before those of the second,
/// whatever their own ids are. The one that is read is computed first, and the
/// others with it in the order they came to be due.
#[test]
fn what_depends_on_a_record_is_due_in_the_order_the_relations_give() {
    let boxes = Boxes::new();
    // The parts 1 and 3 are of the second item, the part 2 of the first.
    for (part, item) in [(1, 2), (2, 1), (3, 2)] {
        boxes
            .store
            .load("part", part, "item_id", Boxes::of("item", item));
        boxes.store.load("part", part, "weight", Value::Float(0.0));
    }
    WEIGHED.with_borrow_mut(Vec::clear);
    boxes.write("box", 1, "count", Value::Int(3));
    get(&boxes.ctx, &Boxes::of("part", 3), "weight").unwrap();
    assert_eq!(WEIGHED.with_borrow(Clone::clone), [3, 2, 1]);
}
