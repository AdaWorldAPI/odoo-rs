//! What a store in front of a database asks of it. The database here answers a
//! few statements and writes all of them down; that the answers of a real one
//! lead to Odoo's rows is what `scripts/oracle` compares.

use std::cell::{Cell as Flag, RefCell};
use std::rc::Rc;

use od_orm::database::{literal, Cell, Database, Failure, Rows};
use od_orm::{Registry, Setup, Store};
use ruff_python_polyfill::{context, ops, Args, Ctx, Dict, Env, Host, Value, R};
use serde_json::json;

const FIELDS: &str = "\
model\tfield\ttype\tcomodel\tinverse_name\tdomain\trelated\tcompute\tstore\tgiven\tdigits\tcurrency_field\tcompany_dependent\tdefault\tinverse\tcontext\tdepends\trelation\tprecompute\tcopy\tondelete\treadonly\tsearch
doc\tcode\tchar\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
doc\tname\tchar\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
doc\tshown\tchar\t\t\t\t\t_shown\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t
doc\ttag_ids\tmany2many\ttag\t\t\t\t\t1\t\t\t\t\t\t\t\t\tdoc_tag:doc_id:tag_id\t\t\t\t\t
doc\taccount\tchar\t\t\t\t\t\t1\t\t\t\t1\t\t\t\t\t\t\t\t\t\t
doc\tkind\tchar\t\t\t\t\t\t1\t\t\t\t\t\"declared\"\t\t\t\t\t\t\t\t\t
doc\tlines\tone2many\tline\tdoc_id\t[[\"kind\", \"=\", \"shown\"]]\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
line\tactive\tboolean\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
line\tdoc_id\tmany2one\tdoc\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
line\tkind\tchar\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
tag\tcode\tchar\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t";
const MODELS: &str =
    "model\torder\trec_name\tactive_name\ndoc\tshown, id\t\t\ntag\tid\t\t\nline\tid\t\t";

/// The records 1 and 2, each with the tags 1 and 2.
#[derive(Default)]
struct Asked {
    statements: RefCell<Vec<String>>,
    /// The next change fails, and what comes after it until it is taken back.
    fails: Flag<bool>,
    broken: Flag<bool>,
    /// What the company has of its own.
    account: RefCell<String>,
}

impl Asked {
    fn since(&self, start: &str) -> Vec<String> {
        let all = self.statements.borrow();
        let from = all.iter().position(|sql| sql.starts_with(start));
        all[from.unwrap_or(all.len())..].to_vec()
    }
}

/// The ids in `ANY('{1,2}'::int[])`.
fn ids(sql: &str) -> Vec<i64> {
    let list = sql.split("'{").nth(1).and_then(|s| s.split("}'").next());
    let ids = list.unwrap_or_default().split(',');
    ids.filter_map(|id| id.parse().ok()).collect()
}

impl Database for Asked {
    fn query(&self, sql: &str) -> Result<Rows, Failure> {
        self.statements.borrow_mut().push(sql.to_owned());
        if sql.starts_with("ROLLBACK TO") {
            self.broken.set(false);
        }
        if self.broken.get() || sql.starts_with("UPDATE") && self.fails.take() {
            self.broken.set(true);
            return Err(Failure {
                state: "23505".into(),
                message: "refused".into(),
            });
        }
        let text = |s: &str| Cell::Text(s.into());
        let column = |t: &str, c: &str, kind: &str| vec![text(t), text(c), text(kind)];
        let there = || ids(sql).into_iter().filter(|id| (1..=2).contains(id));
        let row = |id: i64| json!({ "id": id, "code": "old", "name": "Old", "tag_ids": [1, 2] });
        let rows = if sql.starts_with("SELECT table_name") {
            vec![
                column("doc", "account", "jsonb"),
                column("doc", "code", "varchar"),
                column("doc", "kind", "varchar"),
                column("doc", "id", "int4"),
                column("doc", "name", "jsonb"),
                column("line", "active", "bool"),
                column("line", "doc_id", "int4"),
                column("line", "id", "int4"),
                column("line", "kind", "varchar"),
                column("tag", "code", "varchar"),
                column("tag", "id", "int4"),
            ]
        } else if sql.starts_with("SELECT row_to_json") {
            there().map(|id| vec![Cell::Json(row(id))]).collect()
        } else if sql.starts_with("SELECT DISTINCT ON") {
            let set = |field: &str| vec![text("doc"), text(field), Cell::Json(json!("set"))];
            vec![set("account"), set("kind")]
        } else if sql.starts_with(r#"SELECT "account" -> '1'"#) {
            vec![vec![Cell::Json(json!(self.account.borrow().clone()))]]
        } else if sql.starts_with("SELECT count") {
            vec![vec![Cell::Int(2)]]
        } else {
            Vec::new()
        };
        Ok(Rows {
            names: Vec::new(),
            rows,
        })
    }
}

fn open() -> (Rc<Asked>, Store, Ctx) {
    let asked = Rc::new(Asked::default());
    let store = Store::new(Setup {
        registry: Registry::parse(FIELDS, MODELS, "", "").unwrap(),
        company: 1,
        database: Some(Rc::clone(&asked) as Rc<dyn Database>),
        ..Setup::default()
    });
    let ctx = Ctx::new(store.host(), &[], 12);
    (asked, store, ctx)
}

fn docs(ids: &[i64]) -> Value {
    Value::records("doc", ids.to_vec(), Rc::new(Env::default()))
}

fn dict(name: &str, value: Value) -> Value {
    let mut out = Dict::default();
    out.insert(Value::str(name), value).unwrap();
    Value::dict(out)
}

fn write(ctx: &Ctx, ids: &[i64], name: &str, value: Value) -> R {
    let given = Args::new().pos(dict(name, value));
    ops::call_method(ctx, &docs(ids), "write", given)
}

fn savepoint(store: &Store, ctx: &Ctx, flush: bool) -> context::Entered {
    let cursor = store.env_attr(&Env::default(), "cr").unwrap();
    let args = Args::new().kw("flush", Value::Bool(flush));
    let manager = ops::call_method(ctx, &cursor, "savepoint", args).unwrap();
    context::enter(ctx, &manager).unwrap()
}

#[test]
fn a_record_is_written_that_nobody_read() {
    let (asked, store, ctx) = open();
    write(&ctx, &[1], "code", Value::str("new")).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    let changes = asked.since("UPDATE doc");
    assert!(changes[0].contains(r#"{"code":"new"}"#), "{changes:?}");
    // An assignment that is no `write`.
    ops::setitem(&ctx, &docs(&[2]), Value::str("code"), Value::str("set")).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    let changes = asked.since("UPDATE doc");
    let set = |sql: &String| sql.starts_with("UPDATE") && sql.contains(r#"{"code":"set"}"#);
    assert!(changes.iter().any(set), "{changes:?}");
    let gone = write(&ctx, &[7], "code", Value::str("new")).unwrap_err();
    assert_eq!(&*gone.kind, "odoo.exceptions.MissingError");
}

#[test]
fn written_ids_replace_the_others_and_commands_do_not() {
    let tags = |value: Value| {
        let (_, _, ctx) = open();
        write(&ctx, &[1], "tag_ids", value).unwrap();
        let tags = ops::getitem(&ctx, &docs(&[1]), &Value::str("tag_ids")).unwrap();
        ruff_python_polyfill::format::repr(&tags)
    };
    let ids = |ids: &[i64]| ids.iter().map(|id| Value::Int(*id)).collect::<Vec<_>>();
    assert_eq!(tags(Value::list(ids(&[3]))), "tag(3,)");
    assert_eq!(tags(Value::tuple(ids(&[3, 1]))), "tag(3, 1)");
    let link = Value::tuple(ids(&[4, 3]));
    assert_eq!(tags(Value::list(vec![link])), "tag(1, 2, 3)");
    assert_eq!(tags(Value::list(Vec::new())), "tag(1, 2)");
}

#[test]
fn a_new_record_and_a_stored_one_both_exist() {
    let (_, _, ctx) = open();
    let given = Args::new().pos(dict("code", Value::str("x")));
    let new = ops::call_method(&ctx, &docs(&[]), "new", given).unwrap();
    let Value::Records(new) = new else {
        panic!("no record")
    };
    let all = docs(&[new.ids[0], 2, 7]);
    let there = ops::call_method(&ctx, &all, "exists", Args::new()).unwrap();
    assert!(there.py_eq(&docs(&[new.ids[0], 2])), "{there:?}");
}

#[test]
fn a_count_needs_no_order_and_keeps_to_its_limit() {
    let (asked, _, ctx) = open();
    let domain = |op: &str, value: &str| {
        let leaf = vec![Value::str("name"), Value::str(op), Value::str(value)];
        Value::list(vec![Value::tuple(leaf)])
    };
    let count = |args| ops::call_method(&ctx, &docs(&[]), "search_count", args).unwrap();
    // The order of the model is by a field without a column.
    assert!(count(Args::new().pos(domain("=", "Old"))).py_eq(&Value::Int(2)));
    count(
        Args::new()
            .pos(domain("=", "Old"))
            .kw("limit", Value::Int(1)),
    );
    let counts = asked.since("SELECT count");
    let found = r#"SELECT FROM doc t0 WHERE ((t0."name" ->> 'en_US') = 'Old')"#;
    assert_eq!(counts[0], format!("SELECT count(*) FROM ({found}) t"));
    assert_eq!(
        counts[1],
        format!("SELECT count(*) FROM ({found} LIMIT 1) t")
    );
}

#[test]
fn a_savepoint_takes_back_what_it_cannot_write() {
    let (asked, store, ctx) = open();
    let entered = savepoint(&store, &ctx, true);
    write(&ctx, &[1], "code", Value::str("new")).unwrap();
    asked.fails.set(true);
    let raised = (entered.exit)(&ctx, None).unwrap_err();
    assert_eq!(&*raised.kind, "psycopg2.errors.UniqueViolation");
    assert_eq!(
        asked.since("ROLLBACK"),
        ["ROLLBACK TO SAVEPOINT od_orm", "RELEASE SAVEPOINT od_orm"]
    );
    // The transaction is of use, and the change is gone.
    let code = ops::getitem(&ctx, &docs(&[1]), &Value::str("code")).unwrap();
    assert!(code.py_eq(&Value::str("old")));
}

#[test]
fn only_a_flushing_savepoint_forgets_when_it_is_taken_back() {
    for (flush, code) in [(true, "old"), (false, "new")] {
        let (asked, store, ctx) = open();
        let entered = savepoint(&store, &ctx, flush);
        write(&ctx, &[1], "code", Value::str("new")).unwrap();
        ops::call_method(&ctx, &entered.value, "rollback", Args::new()).unwrap();
        (entered.exit)(&ctx, None).unwrap();
        let now = ops::getitem(&ctx, &docs(&[1]), &Value::str("code")).unwrap();
        assert!(now.py_eq(&Value::str(code)), "flush={flush}: {now:?}");
        assert!(asked.since("UPDATE").is_empty());
    }
}

#[test]
fn a_savepoint_ends_after_an_error_of_the_database() {
    let (asked, store, ctx) = open();
    let entered = savepoint(&store, &ctx, true);
    write(&ctx, &[1], "code", Value::str("new")).unwrap();
    asked.fails.set(true);
    let raised = store.flush_all(&ctx, &store.env()).unwrap_err();
    assert!(!(entered.exit)(&ctx, Some(raised)).unwrap());
    assert_eq!(asked.since("ROLLBACK").len(), 2);
}

#[test]
fn a_negative_zero_begins_no_comment() {
    for x in [-0.0, -1.5] {
        assert!(literal(&Value::Float(x)).unwrap().starts_with(" -"));
    }
    assert_eq!(literal(&Value::Float(0.0)).unwrap(), "0.0");
}

fn found(ctx: &Ctx, asked: &Asked, method: &'static str, args: Args) -> String {
    asked.statements.borrow_mut().clear();
    ops::call_method(ctx, &docs(&[]), method, args).unwrap();
    asked.since("SELECT t0.id").remove(0)
}

fn leaf(name: &str, op: &str, value: Value) -> Value {
    Value::tuple(vec![Value::str(name), Value::str(op), value])
}

#[test]
fn a_search_through_a_list_sees_what_the_list_shows() {
    let (asked, _, ctx) = open();
    let search = |domain: Vec<Value>| {
        let args = Args::new().pos(Value::list(domain));
        found(&ctx, &asked, "search", args.kw("order", Value::str("id")))
    };
    let line = || leaf("lines.kind", "!=", Value::str("x"));
    let sql = search(vec![line()]);
    assert!(sql.contains("t1.\"kind\" IN ('shown')"), "{sql}");
    assert!(sql.contains("t1.active = true"), "{sql}");
    let archived = leaf("lines.active", "=", Value::Bool(false));
    let sql = search(vec![archived]);
    assert!(!sql.contains("active = true"), "{sql}");
    // As a method that searches gives it.
    let ids = ruff_python_polyfill::Set::collect(vec![Value::Int(1)]).unwrap();
    let sql = search(vec![leaf("tag_ids", "in", Value::set(ids))]);
    assert!(sql.contains("r.tag_id IN (1)"), "{sql}");
}

#[test]
fn a_search_takes_its_arguments_by_name_or_by_place() {
    let (asked, _, ctx) = open();
    let (offset, limit, order) = (Value::Int(2), Value::Int(3), Value::str("id desc"));
    let all = || Args::new().pos(Value::list(Vec::new()));
    let named = |args: Args| {
        let args = args.kw("offset", offset.clone()).kw("limit", limit.clone());
        args.kw("order", order.clone())
    };
    let placed = |args: Args| {
        args.pos(offset.clone())
            .pos(limit.clone())
            .pos(order.clone())
    };
    for (method, args) in [
        ("search", named(all())),
        ("search", placed(all())),
        ("search_fetch", named(all())),
        ("search_fetch", placed(all().pos(Value::None))),
    ] {
        let sql = found(&ctx, &asked, method, args);
        assert!(
            sql.ends_with("ORDER BY t0.\"id\" DESC LIMIT 3 OFFSET 2"),
            "{method}: {sql}"
        );
    }
}

#[test]
fn a_default_that_somebody_set_goes_before_that_of_the_field() {
    let (_, _, ctx) = open();
    let names = ["account", "code", "kind"].map(Value::str).to_vec();
    let args = Args::new().pos(Value::list(names));
    let given = ops::call_method(&ctx, &docs(&[]), "default_get", args).unwrap();
    assert!(given.py_eq(&dict("kind", Value::str("set"))), "{given:?}");
}

#[test]
fn what_each_company_has_its_own_of_is_read_again_and_not_written() {
    let (asked, _, ctx) = open();
    let account = || ops::getitem(&ctx, &docs(&[1]), &Value::str("account")).unwrap();
    asked.account.replace("first".into());
    assert!(account().py_eq(&Value::str("first")));
    asked.account.replace("second".into());
    assert!(account().py_eq(&Value::str("first")));
    let names = Args::new().pos(Value::list(vec![Value::str("account")]));
    ops::call_method(&ctx, &docs(&[1]), "invalidate_recordset", names).unwrap();
    assert!(account().py_eq(&Value::str("second")));
    let refused = write(&ctx, &[1], "account", Value::str("x")).unwrap_err();
    assert_eq!(&*refused.kind, "NotLoweredError");
}
