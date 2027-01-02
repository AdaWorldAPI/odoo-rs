//! What a store in front of a database asks of it. The database here answers a
//! few statements and writes all of them down; that the answers of a real one
//! lead to Odoo's rows is what `scripts/oracle` compares.

mod common;

use std::cell::{Cell as Flag, RefCell};
use std::rc::Rc;

use od_orm::database::{literal, Cell, Database, Failure, Rows};
use od_orm::{Registry, Setup, Store, Triggers};
use ruff_python_polyfill::{
    call, class, context, ops, Args, Ctx, Dict, Env, Exc, Host, Method, Value, R,
};
use serde_json::json;

const FIELDS: &str = "\
model\tfield\ttype\tcomodel\tinverse_name\tdomain\trelated\tcompute\tstore\tgiven\tdigits\tcurrency_field\tcompany_dependent\tdefault\tinverse\tcontext\tdepends\trelation\tprecompute\tcopy\tondelete\treadonly\tsearch\tclass\town
doc\tcode\tchar\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
doc\tname\tchar\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t\tfields_textual.Char\t{\"translate\":true}
doc\tshown\tchar\t\t\t\t\t_shown\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t
doc\ttag_ids\tmany2many\ttag\t\t\t\t\t1\t\t\t\t\t\t\t\t\tdoc_tag:doc_id:tag_id\t\t\t\t\t
doc\taccount\tchar\t\t\t\t\t\t1\t\t\t\t1\t\t\t\t\t\t\t\t\t\t
doc\tkind\tchar\t\t\t\t\t\t1\t\t\t\t\t\"declared\"\t\t\t\t\t\t\t\t\t
doc\tlines\tone2many\tline\tdoc_id\t[[\"kind\", \"=\", \"shown\"]]\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
doc\tline_ids\tmany2many\tline\t\t\t\t\t1\t\t\t\t\t\t\t\t\tdoc_line:doc_id:line_id\t\t\t\t\t
doc\tfound_ids\tmany2many\ttag\t\t\t\t_found\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t_search_found
doc\ttotal\tchar\t\t\t\t\t_total\t1\t\t\t\t\t\t\t\tfound_ids.code
doc\ttitle\tchar\t\t\t\t\t_title\t1\t\t\t\t\t\t\t\tkind\t\t\t\t\t\t\tfields_textual.Char\t{\"translate\":true}
doc\tsized\tmany2one\ttag\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\tset null\t1\t\tfields_relational.Many2one\t{\"index\":true,\"sizes\":[1,[2]],\"?\":[\"domain\"]}
doc\tkinds\tmany2many\ttag\t\t\t\t\t1\t\t\t\t\t\t\t\t\tdoc_kind:doc_id:tag_id\t\t\t\t\t\tfields_relational.Many2many\t{\"context\":{\"lang\":\"x\"},\"domain\":[[\"code\",\"=\",\"kind\"]]}
line\tactive\tboolean\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
line\tdoc_id\tmany2one\tdoc\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
line\tkind\tchar\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
line\trank\tchar\t\t\t\t\t_rank\t1\t\t\t\t\t\t\t\tactive
line\tarea\tchar\t\t\t\t\t_area\t1\t\t\t\t\t\t\t\tactive,kind
tag\tcode\tchar\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
tag\tdoc_ids\tmany2many\tdoc\t\t\t\t\t1\t\t\t\t\t\t\t\t\tdoc_tag:tag_id:doc_id\t\t\t\t\t
tag\timage\tbinary\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
doc\timage\tbinary\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t
doc\twrite_uid\tinteger\t\t\t\t\t\t1\t\t\t\t\t\t\t\t\t\t\t\t\t\t";
const MODELS: &str =
    "model\torder\trec_name\tactive_name\ndoc\tshown, id\t\t\ntag\tid\t\t\nline\trank, id\t\tactive";

/// The records 1 and 2, each with the tags 1 and 2.
#[derive(Default)]
struct Asked {
    statements: RefCell<Vec<String>>,
    /// The next change fails, and what comes after it until it is taken back.
    fails: Flag<bool>,
    broken: Flag<bool>,
    /// What the company has of its own.
    account: RefCell<String>,
    /// The line 2 is archived.
    archived: Flag<bool>,
    /// Whether Odoo's filestore is at hand.
    files: Flag<bool>,
    /// A statement changes each code and kind.
    renamed: Flag<bool>,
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
    fn file(&self, name: &str) -> Result<Option<String>, Failure> {
        self.statements.borrow_mut().push(format!("FILE {name}"));
        Ok(self.files.get().then(|| "Zmk=".to_owned()))
    }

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
        let deleted = |id: &i64| {
            let all = self.statements.borrow();
            let mut gone = all.iter().filter(|s| s.starts_with("DELETE FROM tag"));
            sql.contains("FROM tag") && gone.any(|s| ids(s).contains(id))
        };
        let is_there = |id: &i64| matches!(id, 1 | 2 | 9 | 41..=44) && !deleted(id);
        let there = || ids(sql).into_iter().filter(is_there);
        let tags = |id| {
            if id == 9 {
                json!([41, 42, 43, 44])
            } else {
                json!([1, 2])
            }
        };
        if sql.starts_with("UPDATE doc SET code = 'new'") {
            self.renamed.set(true);
        }
        let (code, kind) = match self.renamed.get() {
            true => ("new", json!("new")),
            false => ("old", json!(null)),
        };
        let row = |id: i64| json!({ "id": id, "code": code, "kind": kind, "name": "Old", "tag_ids": tags(id), "doc_ids": [1, 2], "line_ids": [1, 2] });
        let rows = if sql.starts_with("SELECT c.relname::text") {
            vec![
                column("doc", "account", "jsonb"),
                column("doc", "code", "varchar"),
                // Of one test alone, which adds the field.
                column("doc", "grand", "varchar"),
                column("doc", "kind", "varchar"),
                column("doc", "id", "int4"),
                column("doc", "name", "jsonb"),
                column("doc", "sized", "int4"),
                column("doc", "title", "jsonb"),
                column("doc", "total", "varchar"),
                column("doc", "write_uid", "int4"),
                column("line", "active", "bool"),
                column("line", "doc_id", "int4"),
                column("line", "id", "int4"),
                column("line", "kind", "varchar"),
                column("line", "area", "varchar"),
                column("line", "rank", "varchar"),
                column("tag", "code", "varchar"),
                column("tag", "id", "int4"),
                // Of one test alone too.
                column("tag", "mine", "varchar"),
                column("tag", "owner", "int4"),
            ]
        } else if sql.starts_with("SELECT id FROM line WHERE \"doc_id\"") {
            vec![vec![Cell::Int(1)], vec![Cell::Int(2)]]
        } else if sql.starts_with("SELECT row_to_json") && sql.contains("FROM line") {
            let line = |id: i64| json!({ "id": id, "active": id != 2 || !self.archived.get(), "doc_id": 1, "kind": "shown", "area": "x", "rank": format!("{}", 9 - id) });
            there().map(|id| vec![Cell::Json(line(id))]).collect()
        } else if sql.starts_with("SELECT row_to_json") {
            there().map(|id| vec![Cell::Json(row(id))]).collect()
        } else if sql.starts_with("SELECT model, res_id") && sql.contains("'known'") {
            vec![vec![text("doc"), Cell::Int(2)]]
        } else if sql.starts_with("SELECT model, res_id") && sql.contains("'deleted'") {
            vec![vec![text("doc"), Cell::Int(7)]]
        } else if sql.starts_with("SELECT tag_id FROM doc_kind") {
            vec![vec![Cell::Int(1)], vec![Cell::Int(2)]]
        } else if sql.contains("FROM ir_attachment") {
            // The tag 2 has an image in the filestore, the document 1 one here.
            let file = sql.contains("'tag'") && sql.contains("res_id = 2");
            let here = sql.contains("'doc'") && sql.contains("res_id = 1");
            if file {
                vec![vec![Cell::Null, text("ab/abcdef")]]
            } else if here {
                vec![vec![text("aGk="), Cell::Null]]
            } else {
                Vec::new()
            }
        } else if sql.starts_with("SELECT id FROM res_company") {
            vec![vec![Cell::Int(1)], vec![Cell::Int(2)]]
        } else if sql.starts_with(r#"SELECT "account" FROM doc"#) {
            // The company 9 is gone.
            vec![vec![Cell::Json(
                json!({ "1": "first", "2": "other", "9": "gone" }),
            )]]
        } else if sql.starts_with("SELECT id FROM") {
            there().map(|id| vec![Cell::Int(id)]).collect()
        } else if sql.starts_with("SELECT DISTINCT ON") {
            let set = |field: &str| vec![text("doc"), text(field), Cell::Json(json!("set"))];
            vec![set("account"), set("kind")]
        } else if sql.starts_with(r#"SELECT "account" -> '1'"#) {
            vec![vec![Cell::Json(json!(self.account.borrow().clone()))]]
        } else if sql.starts_with(r#"SELECT COALESCE("name" ->> 'fr_FR', "name" ->> 'en_US')"#) {
            vec![vec![text("Vieux")]]
        } else if sql.starts_with(r#"SELECT "name" FROM doc WHERE"#) {
            vec![vec![Cell::Json(
                json!({ "en_US": "Old", "fr_FR": "Vieux" }),
            )]]
        } else if sql.starts_with("SELECT name FROM ir_module_module") {
            vec![vec![text("base")], vec![text("docs")]]
        } else if sql.starts_with("SELECT nextval") {
            vec![vec![Cell::Int(3)]]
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

/// The table, with an empty cell where a row says nothing, and the class of each
/// field.
fn fields() -> String {
    with_classes(FIELDS)
}

fn with_classes(fields: &str) -> String {
    let columns: Vec<&str> = fields.lines().next().unwrap().split('\t').collect();
    let class = columns.iter().position(|c| *c == "class").unwrap();
    let mut lines = fields.lines().map(|line| {
        let mut cells: Vec<&str> = line.split('\t').collect();
        cells.resize(columns.len(), "");
        if cells[class].is_empty() {
            cells[class] = common::class_of(cells[2]);
        }
        cells.join("\t")
    });
    let first = lines.next().unwrap();
    lines.fold(first, |all, line| all + "\n" + &line)
}

fn open() -> (Rc<Asked>, Store, Ctx) {
    open_with(&[])
}

fn open_with(methods: &'static [Method]) -> (Rc<Asked>, Store, Ctx) {
    open_in_order(methods, None)
}

fn open_in_order(
    methods: &'static [Method],
    triggers: Option<&'static Triggers>,
) -> (Rc<Asked>, Store, Ctx) {
    let asked = Rc::new(Asked::default());
    let store = Store::new(Setup {
        registry: Registry::parse(&fields(), MODELS, "", "").unwrap().into(),
        triggers,
        company: 1,
        database: Some(Rc::clone(&asked) as Rc<dyn Database>),
        ..Setup::default()
    });
    let ctx = Ctx::new(store.host(), methods, 12).with_classes(od_generated::CLASSES);
    (asked, store, ctx)
}

fn docs(ids: &[i64]) -> Value {
    Value::records("doc", ids.to_vec(), common::root())
}

/// The environment in which what is archived is seen too.
fn seeing_all(store: &Store) -> Rc<Env> {
    let mut context = Dict::default();
    let seen = context.insert(Value::str("active_test"), Value::Bool(false));
    seen.unwrap();
    Rc::new(Env {
        context: Rc::new(context),
        ..(*store.env()).clone()
    })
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

/// A many2many that two models read from either side is one table: what one
/// side is given the other says too, and the rows are written once.
#[test]
fn the_other_side_of_a_many2many_says_what_this_side_was_given() {
    let (asked, store, ctx) = open();
    let tag = Value::records("tag", vec![1], store.env());
    let shown = |of: &Value, name: &str| {
        ruff_python_polyfill::format::repr(&ops::getitem(&ctx, of, &Value::str(name)).unwrap())
    };
    assert_eq!(shown(&tag, "doc_ids"), "doc(1, 2)");
    // The document 1 loses the tag 1 and gets the tag 3, which is not loaded.
    let ids = Value::list(vec![Value::Int(2), Value::Int(3)]);
    write(&ctx, &[1], "tag_ids", ids).unwrap();
    assert_eq!(shown(&tag, "doc_ids"), "doc(2,)");
    assert_eq!(shown(&docs(&[1]), "tag_ids"), "tag(2, 3)");
    // The rows are written by the side that was given them, and once.
    let changes = || {
        store.flush_all(&ctx, &store.env()).unwrap();
        let all = asked.statements.borrow();
        let of = |start: &str| {
            let rows = all.iter().filter(|sql| sql.contains(" doc_tag "));
            rows.filter(|sql| sql.starts_with(start)).count()
        };
        (of("INSERT"), of("DELETE"))
    };
    assert_eq!(changes(), (1, 1));
    // And back from the other side.
    let both = Value::list(vec![Value::Int(2), Value::Int(1)]);
    ops::setitem(&ctx, &tag, Value::str("doc_ids"), both).unwrap();
    assert_eq!(shown(&docs(&[1]), "tag_ids"), "tag(2, 3, 1)");
    assert_eq!(changes(), (2, 1));
    let all = asked.statements.borrow();
    assert!(all.iter().any(|sql| sql.contains("ON CONFLICT DO NOTHING")));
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
fn nothing_is_kept_from_within_a_savepoint() {
    let (asked, store, ctx) = open();
    let cursor = store.env_attr(&Env::default(), "cr").unwrap();
    let call = |name| ops::call_method(&ctx, &cursor, name, Args::new());
    let within = savepoint(&store, &ctx, true);
    let refused = call("commit").unwrap_err();
    assert_eq!(&*refused.kind, "NotLoweredError");
    (within.exit)(&ctx, None).unwrap();
    // After it, what was done before is kept, and a rollback goes back to that.
    call("commit").unwrap();
    call("rollback").unwrap();
    assert_eq!(
        asked.since("SAVEPOINT"),
        [
            "SAVEPOINT od_orm",
            "RELEASE SAVEPOINT od_orm",
            "SAVEPOINT od_kept",
            "ROLLBACK TO SAVEPOINT od_kept"
        ]
    );
}

/// What waits for the changes to be kept goes when they do.
#[test]
fn a_rollback_forgets_what_waits_for_the_commit() {
    let (_, store, _) = open();
    let ctx = Ctx::new(store.host(), od_generated::METHODS, 12).with_classes(od_generated::CLASSES);
    let cursor = store.env_attr(&Env::default(), "cr").unwrap();
    let on_cursor = |name| ops::call_method(&ctx, &cursor, name, Args::new()).unwrap();
    let ran = Rc::new(Flag::new(0));
    let wait = || {
        let ran = Rc::clone(&ran);
        let work = call::func("work", move |_, _| {
            ran.set(ran.get() + 1);
            Ok(Value::None)
        });
        let waiting = ops::attr(&ctx, &cursor, "precommit").unwrap();
        ops::call_method(&ctx, &waiting, "add", Args::new().pos(work)).unwrap();
    };
    on_cursor("commit");
    wait();
    on_cursor("rollback");
    on_cursor("commit");
    assert_eq!(ran.get(), 0);
    wait();
    on_cursor("commit");
    assert_eq!(ran.get(), 1);
}

/// A savepoint is open until it is released, so also while its end writes what
/// is due.
#[test]
fn nothing_is_kept_while_a_savepoint_ends() {
    const METHODS: &[Method] = &[Method {
        model: "line",
        name: "_rank",
        f: |ctx, args| {
            let env = ops::attr(ctx, &args.pos[0], "env")?;
            let cursor = ops::attr(ctx, &env, "cr")?;
            ops::call_method(ctx, &cursor, "commit", Args::new())
        },
    }];
    let (asked, store, ctx) = open_with(METHODS);
    let within = savepoint(&store, &ctx, true);
    let line = Value::records("line", vec![1], common::root());
    let given = Args::new().pos(dict("active", Value::Bool(false)));
    ops::call_method(&ctx, &line, "write", given).unwrap();
    let refused = (within.exit)(&ctx, None).unwrap_err();
    assert_eq!(&*refused.message, "env.cr.commit() within a savepoint");
    assert!(asked.since("SAVEPOINT od_kept").is_empty());
    // It is over, also after an error.
    let cursor = store.env_attr(&Env::default(), "cr").unwrap();
    ops::call_method(&ctx, &cursor, "commit", Args::new()).unwrap();
}

#[test]
fn fields_get_takes_its_fields_by_name_as_well() {
    let (_, _store, ctx) = open();
    let names = |given: Args| {
        let given = given.kw("attributes", Value::list(vec![Value::str("type")]));
        let all = ops::call_method(&ctx, &docs(&[]), "fields_get", given).unwrap();
        all.with_dict(|fields| fields.map.len())
    };
    let one = || Value::list(vec![Value::str("code")]);
    assert_eq!(names(Args::new().pos(one())), 1);
    assert_eq!(names(Args::new().kw("allfields", one())), 1);
    assert!(names(Args::new()) > 1);
    assert_eq!(
        names(Args::new().kw("allfields", Value::None)),
        names(Args::new())
    );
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

#[test]
fn a_default_that_somebody_set_goes_before_that_of_the_field() {
    let (_, _, ctx) = open();
    let names = ["account", "code", "kind"].map(Value::str).to_vec();
    let args = Args::new().pos(Value::list(names));
    let given = ops::call_method(&ctx, &docs(&[]), "default_get", args).unwrap();
    // Also where each company has its own value, when the field has no default.
    let expected = dict("kind", Value::str("set"));
    if let Value::Dict(all) = &expected {
        let mut all = all.borrow_mut();
        all.insert(Value::str("account"), Value::str("set"))
            .unwrap();
    }
    assert!(given.py_eq(&expected), "{given:?}");
}

#[test]
fn what_each_company_has_its_own_of_is_read_again() {
    let (asked, _, ctx) = open();
    let account = || ops::getitem(&ctx, &docs(&[1]), &Value::str("account")).unwrap();
    asked.account.replace("first".into());
    assert!(account().py_eq(&Value::str("first")));
    asked.account.replace("second".into());
    assert!(account().py_eq(&Value::str("first")));
    let names = Args::new().pos(Value::list(vec![Value::str("account")]));
    ops::call_method(&ctx, &docs(&[1]), "invalidate_recordset", names).unwrap();
    assert!(account().py_eq(&Value::str("second")));
}

/// Two fields that were to be forgotten one after the other are both read again after a
/// statement, and nothing of it is taken for what somebody gave.
#[test]
fn what_a_statement_changed_is_read_again_field_by_field() {
    let (asked, store, ctx) = open();
    let of = |name: &str| ops::getitem(&ctx, &docs(&[1]), &Value::str(name)).unwrap();
    assert!(of("code").py_eq(&Value::str("old")));
    for name in ["code", "kind"] {
        let names = Args::new().pos(Value::list(vec![Value::str(name)]));
        ops::call_method(&ctx, &docs(&[1]), "invalidate_recordset", names).unwrap();
    }
    let sql = "UPDATE doc SET code = 'new', kind = 'new' WHERE id = 1";
    store.ask(sql, &Value::None).unwrap();
    for name in ["code", "kind"] {
        assert!(of(name).py_eq(&Value::str("new")), "{name}");
    }
    store.flush_all(&ctx, &store.env()).unwrap();
    assert_eq!(
        asked
            .since("UPDATE doc")
            .iter()
            .filter(|sql| sql.starts_with("UPDATE"))
            .count(),
        1
    );
}

/// Who asks for a relation does not see what is archived, unless the context says so.
#[test]
fn what_is_archived_is_not_seen_in_a_relation() {
    let (asked, store, ctx) = open();
    asked.archived.set(true);
    let seen = |env: &Rc<Env>| {
        let doc = Value::records("doc", vec![1], Rc::clone(env));
        let lines = ops::getitem(&ctx, &doc, &Value::str("line_ids")).unwrap();
        match lines {
            Value::Records(lines) => lines.ids.to_vec(),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(seen(&store.env()), [1]);
    assert_eq!(seen(&seeing_all(&store)), [2, 1]);
}

/// The others keep theirs, and one whose value is the default is left out.
#[test]
fn what_each_company_has_its_own_of_is_written_for_its_company() {
    for (new, expected) in [
        ("x", json!({ "1": "x", "2": "other" })),
        ("set", json!({ "2": "other" })),
    ] {
        let (asked, store, ctx) = open();
        asked.account.replace("first".into());
        write(&ctx, &[1], "account", Value::str(new)).unwrap();
        let account = ops::getitem(&ctx, &docs(&[1]), &Value::str("account")).unwrap();
        assert!(account.py_eq(&Value::str(new)));
        store.flush_all(&ctx, &store.env()).unwrap();
        let written = asked.since("UPDATE doc");
        assert!(written[0].contains(&expected.to_string()), "{written:?}");
    }
}

/// What it has already is not written.
#[test]
fn the_same_value_for_a_company_is_not_written() {
    let (asked, store, ctx) = open();
    asked.account.replace("first".into());
    write(&ctx, &[1], "account", Value::str("first")).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    let written = asked.since("UPDATE doc");
    assert!(
        !written.iter().any(|sql| sql.contains("account")),
        "{written:?}"
    );
}

/// What the store says of a field that a class answers for.
#[test]
fn a_field_has_of_its_own_what_the_registry_says() {
    let (_, store, ctx) = open();
    assert_eq!(
        store.field_class("doc", "sized"),
        Some("odoo.orm.fields_relational.Many2one")
    );
    assert_eq!(
        store.field_class("doc", "id"),
        Some("odoo.orm.fields_misc.Id")
    );
    assert_eq!(store.field_class("doc", "missing"), None);
    let own = |attr| store.field_own(&ctx, "doc", "sized", attr);
    let shown = |attr| {
        own(attr)
            .unwrap()
            .map(|v| ruff_python_polyfill::format::repr(&v))
    };
    for (attr, expected) in [
        ("model_name", "'doc'"),
        ("comodel_name", "'tag'"),
        ("ondelete", "'set null'"),
        ("readonly", "True"),
        ("index", "True"),
        ("sizes", "(1, (2,))"),
        ("compute", "None"),
    ] {
        assert_eq!(shown(attr).as_deref(), Some(expected), "{attr}");
    }
    // The class has it, or else nobody here knows.
    assert_eq!(shown("bypass_search_access"), None);
    for attr in ["domain", "string"] {
        assert_eq!(&*own(attr).unwrap_err().kind, "NotLoweredError", "{attr}");
    }
}

thread_local! {
    /// Whether the next search is refused.
    static REFUSES: Flag<bool> = const { Flag::new(false) };
}

/// The document 2 leads to the tag 1 by a relation that is computed.
const LEADING: &[Method] = &[
    Method {
        model: "doc",
        name: "_found",
        f: |ctx, args| {
            let tags = Value::records("tag", vec![1], common::root());
            ops::setattr(ctx, &args.pos[0], "found_ids", tags)?;
            Ok(Value::None)
        },
    },
    Method {
        model: "doc",
        name: "_total",
        f: |ctx, args| {
            ops::setattr(ctx, &args.pos[0], "total", Value::str("again"))?;
            Ok(Value::None)
        },
    },
    Method {
        model: "doc",
        name: "search",
        f: |_, args| {
            if REFUSES.take() {
                return Err(Exc::new("odoo.exceptions.UserError", "not now"));
            }
            let domain = ruff_python_polyfill::format::repr(&args.pos[1]);
            assert_eq!(domain, "[('found_ids', 'in', [1])]");
            Ok(docs(&[2]))
        },
    },
];

/// The documents whose total was written after `ask`.
fn totalled(ask: &dyn Fn(&Ctx, &Value)) -> Vec<String> {
    let (asked, store, ctx) = open_with(LEADING);
    let tag = Value::records("tag", vec![1], common::root());
    ask(&ctx, &tag);
    store.flush_all(&ctx, &store.env()).unwrap();
    let mut changes = asked.since("");
    changes.retain(|sql| sql.starts_with("UPDATE") && sql.contains(r#"{"total":"again"}"#));
    changes
}

/// Which records a computed relation leads from is asked with a search, once
/// the record that changed is whole.
#[test]
fn what_a_computed_relation_leads_from_is_searched_for() {
    let changes = totalled(&|ctx, tag| {
        let given = Args::new().pos(dict("code", Value::str("new")));
        ops::call_method(ctx, tag, "write", given).unwrap();
    });
    assert!(
        changes.len() == 1 && changes[0].contains("t.id = 2"),
        "{changes:?}"
    );
}

/// The computed relation itself is not read for that: to read it computes what
/// it reads before its turn.
#[test]
fn what_a_search_finds_is_not_read() {
    thread_local!(static READ: Flag<u8> = const { Flag::new(0) });
    const METHODS: &[Method] = &[
        Method {
            model: "doc",
            name: "_found",
            f: |ctx, args| {
                READ.set(READ.get() + 1);
                (LEADING[0].f)(ctx, args)
            },
        },
        Method {
            model: "doc",
            name: "_total",
            f: LEADING[1].f,
        },
        Method {
            model: "doc",
            name: "search",
            f: LEADING[2].f,
        },
    ];
    let (asked, store, ctx) = open_with(METHODS);
    let tag = Value::records("tag", vec![1], common::root());
    let given = Args::new().pos(dict("code", Value::str("new")));
    ops::call_method(&ctx, &tag, "write", given).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    let changes = asked.since("");
    let again = |sql: &&String| sql.starts_with("UPDATE") && sql.contains(r#"{"total":"again"}"#);
    assert_eq!(changes.iter().filter(again).count(), 1, "{changes:?}");
    assert_eq!(READ.get(), 0);
}

/// Before a write that modifies relations changes anything, Odoo searches for
/// all that depends on them, `modified(..., before=True)`, and marks it after
/// that: a search that writes out what it reads does not compute what the same
/// write makes due. After any other write it marks what it comes to at once.
#[test]
fn a_changed_relation_is_searched_for_before_anything_is_due() {
    thread_local! {
        static SEARCHES: Flag<bool> = const { Flag::new(false) };
        static RAN: RefCell<Vec<bool>> = const { RefCell::new(Vec::new()) };
    }
    const METHODS: &[Method] = &[
        Method {
            model: "doc",
            name: "_total",
            f: LEADING[1].f,
        },
        Method {
            model: "doc",
            name: "search",
            f: |ctx, _| {
                SEARCHES.set(true);
                let tags = Value::records("tag", Vec::new(), common::root());
                let done = ops::call_method(ctx, &tags, "flush_model", Args::new());
                SEARCHES.set(false);
                done.map(|_| docs(&[2]))
            },
        },
        Method {
            model: "tag",
            name: "_mine",
            f: |ctx, args| {
                RAN.with_borrow_mut(|ran| ran.push(SEARCHES.get()));
                ops::setattr(ctx, &args.pos[0], "mine", Value::str("m"))?;
                Ok(Value::None)
            },
        },
    ];
    let more = "tag\towner\tmany2one\tline\t\t\t\t\t1\n\
        tag\tmine\tchar\t\t\t\t\t_mine\t1\t\t\t\t\t\t\t\towner,code";
    let all = FIELDS.replace("found_ids.code", "found_ids.code,found_ids.owner");
    let all = with_classes(&format!("{all}\n{more}"));
    // What is due on the tag itself comes first.
    let after = r#"[["tag.mine"],[["doc.found_ids",[["doc.total"],[]]]]]"#;
    let trees = format!("field\ttree\ntag.code\t{after}\ntag.owner\t{after}");
    let triggers: &Triggers = Box::leak(Box::new(Triggers::parse(&trees).unwrap()));
    let ran = |name: &str, value: Value| {
        let store = Store::new(Setup {
            registry: Registry::parse(&all, MODELS, "", "").unwrap().into(),
            triggers: Some(triggers),
            company: 1,
            database: Some(Rc::new(Asked::default()) as Rc<dyn Database>),
            ..Setup::default()
        });
        let ctx = Ctx::new(store.host(), METHODS, 12).with_classes(od_generated::CLASSES);
        let tag = Value::records("tag", vec![1], common::root());
        let given = Args::new().pos(dict(name, value));
        ops::call_method(&ctx, &tag, "write", given).unwrap();
        store.flush_all(&ctx, &store.env()).unwrap();
        RAN.take()
    };
    // Whether it was during the search that each was computed.
    assert_eq!(ran("owner", Value::Int(1)), [false]);
    assert_eq!(ran("code", Value::str("new")), [true]);
}

/// What leads to a record that is deleted is searched for while it is there.
#[test]
fn a_deletion_is_told_to_what_a_search_finds() {
    let changes = totalled(&|ctx, tag| {
        ops::call_method(ctx, tag, "unlink", Args::new()).unwrap();
    });
    assert!(
        changes.len() == 1 && changes[0].contains("t.id = 2"),
        "{changes:?}"
    );
}

/// What a refused search was to find is still due after a savepoint is taken
/// back, which keeps what was changed.
#[test]
fn a_refused_search_is_asked_again() {
    let changes = totalled(&|ctx, tag| {
        let given = Args::new().pos(dict("code", Value::str("new")));
        REFUSES.set(true);
        let refused = ops::call_method(ctx, tag, "write", given).unwrap_err();
        assert_eq!(&*refused.message, "not now");
    });
    assert!(
        changes.len() == 1 && changes[0].contains("t.id = 2"),
        "{changes:?}"
    );
}

/// A search for what depends on a change waits while a method computes: it
/// reads fields that the method may be computing, and would find nothing
/// through one of those. Odoo searches when the change is made.
#[test]
fn nothing_is_searched_for_while_a_method_computes() {
    thread_local! {
        static COMPUTES: Flag<bool> = const { Flag::new(false) };
        static SEARCHED: Flag<bool> = const { Flag::new(false) };
    }
    const METHODS: &[Method] = &[
        Method {
            model: "doc",
            name: "_found",
            f: LEADING[0].f,
        },
        Method {
            model: "doc",
            name: "_total",
            f: LEADING[1].f,
        },
        Method {
            model: "doc",
            name: "search",
            f: |_, _| {
                assert!(!COMPUTES.get(), "a search while a method computes");
                SEARCHED.set(true);
                Ok(docs(&[2]))
            },
        },
        Method {
            model: "line",
            name: "_area",
            f: |ctx, args| {
                ops::setattr(ctx, &args.pos[0], "area", Value::str("x"))?;
                Ok(Value::None)
            },
        },
        // It changes the tag, and writes out the lines before it is done.
        Method {
            model: "line",
            name: "_rank",
            f: |ctx, args| {
                COMPUTES.set(true);
                let tag = Value::records("tag", vec![1], common::root());
                let given = Args::new().pos(dict("code", Value::str("new")));
                ops::call_method(ctx, &tag, "write", given)?;
                ops::call_method(ctx, &args.pos[0], "flush_model", Args::new())?;
                COMPUTES.set(false);
                ops::setattr(ctx, &args.pos[0], "rank", Value::str("0"))?;
                Ok(Value::None)
            },
        },
    ];
    let (asked, store, ctx) = open_with(METHODS);
    let line = Value::records("line", vec![1], common::root());
    let given = Args::new().pos(dict("active", Value::Bool(false)));
    ops::call_method(&ctx, &line, "write", given).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    // It was searched for afterwards, and what it found was computed again.
    assert!(SEARCHED.get());
    let changes = asked.since("");
    let again = |sql: &&String| sql.starts_with("UPDATE") && sql.contains(r#"{"total":"again"}"#);
    assert_eq!(changes.iter().filter(again).count(), 1, "{changes:?}");
}

/// Odoo reads the records of a many2many in the order of their model, so what
/// that order reads is computed before the database is asked: once, when the
/// field is first read.
#[test]
fn what_orders_a_many2many_is_computed_before_it_is_read() {
    thread_local! {
        static RANKED: Flag<u8> = const { Flag::new(0) };
    }
    const METHODS: &[Method] = &[
        Method {
            model: "line",
            name: "_area",
            f: |ctx, args| {
                ops::setattr(ctx, &args.pos[0], "area", Value::str("x"))?;
                Ok(Value::None)
            },
        },
        Method {
            model: "line",
            name: "_rank",
            f: |ctx, args| {
                RANKED.set(RANKED.get() + 1);
                ops::setattr(ctx, &args.pos[0], "rank", Value::str("0"))?;
                Ok(Value::None)
            },
        },
    ];
    let (_, _, ctx) = open_with(METHODS);
    let line = Value::records("line", vec![1], common::root());
    let given = Args::new().pos(dict("active", Value::Bool(false)));
    ops::call_method(&ctx, &line, "write", given).unwrap();
    // The lines are ordered by their rank, which is due now. The tags are
    // ordered by their id, which nothing computes.
    ops::getitem(&ctx, &docs(&[1, 2]), &Value::str("tag_ids")).unwrap();
    assert_eq!(RANKED.get(), 0);
    ops::getitem(&ctx, &docs(&[1]), &Value::str("line_ids")).unwrap();
    assert_eq!(RANKED.get(), 1);
    // The document 2 was loaded with it, so Odoo has its lines too.
    let given = Args::new().pos(dict("active", Value::Bool(true)));
    ops::call_method(&ctx, &line, "write", given).unwrap();
    ops::getitem(&ctx, &docs(&[2]), &Value::str("line_ids")).unwrap();
    ops::getitem(&ctx, &docs(&[1]), &Value::str("line_ids")).unwrap();
    assert_eq!(RANKED.get(), 1);
}

/// What a method computes is not computed again because the method itself
/// changes what it depends on: Odoo does not mark what is being computed.
#[test]
fn a_method_that_changes_what_it_depends_on_runs_once() {
    thread_local! {
        static RUNS: Flag<u8> = const { Flag::new(0) };
    }
    const METHODS: &[Method] = &[
        Method {
            model: "doc",
            name: "_found",
            f: LEADING[0].f,
        },
        Method {
            model: "doc",
            name: "_total",
            f: |ctx, args| {
                RUNS.set(RUNS.get() + 1);
                assert!(RUNS.get() < 5, "it is computed again and again");
                let tag = Value::records("tag", vec![1], common::root());
                let given = Args::new().pos(dict("code", Value::str("new")));
                ops::call_method(ctx, &tag, "write", given)?;
                ops::setattr(ctx, &args.pos[0], "total", Value::str("again"))?;
                Ok(Value::None)
            },
        },
        Method {
            model: "doc",
            name: "search",
            f: |_, _| Ok(docs(&[2])),
        },
    ];
    let (_, store, ctx) = open_with(METHODS);
    let tag = Value::records("tag", vec![1], common::root());
    let given = Args::new().pos(dict("code", Value::str("new")));
    ops::call_method(&ctx, &tag, "write", given).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    assert_eq!(RUNS.get(), 1);
}

/// What depends on a record that a method deletes is searched for before the
/// record is gone, also while the method computes.
#[test]
fn what_depends_on_a_record_is_found_before_a_method_deletes_it() {
    thread_local! {
        static SEARCHED: Flag<bool> = const { Flag::new(false) };
    }
    const METHODS: &[Method] = &[
        Method {
            model: "doc",
            name: "_found",
            f: LEADING[0].f,
        },
        Method {
            model: "doc",
            name: "_total",
            f: LEADING[1].f,
        },
        Method {
            model: "doc",
            name: "search",
            f: |_, _| {
                SEARCHED.set(true);
                Ok(docs(&[2]))
            },
        },
        Method {
            model: "line",
            name: "_area",
            f: |ctx, args| {
                ops::setattr(ctx, &args.pos[0], "area", Value::str("x"))?;
                Ok(Value::None)
            },
        },
        Method {
            model: "line",
            name: "_rank",
            f: |ctx, args| {
                let tag = Value::records("tag", vec![1], common::root());
                ops::call_method(ctx, &tag, "unlink", Args::new())?;
                ops::setattr(ctx, &args.pos[0], "rank", Value::str("0"))?;
                Ok(Value::None)
            },
        },
    ];
    let (asked, store, ctx) = open_with(METHODS);
    let line = Value::records("line", vec![1], common::root());
    let given = Args::new().pos(dict("active", Value::Bool(false)));
    ops::call_method(&ctx, &line, "write", given).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    assert!(SEARCHED.get());
    let changes = asked.since("");
    let again = |sql: &&String| sql.starts_with("UPDATE") && sql.contains(r#"{"total":"again"}"#);
    assert_eq!(changes.iter().filter(again).count(), 1, "{changes:?}");
}

thread_local! {
    /// The store of the test that runs, for a method that asks it itself.
    static STORE: RefCell<Option<Store>> = const { RefCell::new(None) };
}

/// Of two changes that wait for one search, each marks what it does not hold:
/// what only the first held is computed again because of the second.
#[test]
fn a_change_marks_what_an_earlier_one_held() {
    const METHODS: &[Method] = &[
        Method {
            model: "doc",
            name: "_found",
            f: LEADING[0].f,
        },
        Method {
            model: "doc",
            name: "_total",
            f: LEADING[1].f,
        },
        Method {
            model: "doc",
            name: "search",
            f: |_, _| Ok(docs(&[2])),
        },
        Method {
            model: "line",
            name: "_area",
            f: |ctx, args| {
                ops::setattr(ctx, &args.pos[0], "area", Value::str("x"))?;
                Ok(Value::None)
            },
        },
        // It changes the tag twice: once while the total is held, once not.
        Method {
            model: "line",
            name: "_rank",
            f: |ctx, args| {
                let store = STORE.with(|store| store.borrow().clone()).unwrap();
                let tag = Value::records("tag", vec![1], common::root());
                let change = |code: &str| {
                    let given = Args::new().pos(dict("code", Value::str(code)));
                    ops::call_method(ctx, &tag, "write", given)
                };
                store.protecting("doc", &[2], &["total".into()], || change("new"))?;
                change("newer")?;
                ops::setattr(ctx, &args.pos[0], "rank", Value::str("0"))?;
                Ok(Value::None)
            },
        },
    ];
    let (asked, store, ctx) = open_with(METHODS);
    STORE.set(Some(store.clone()));
    let line = Value::records("line", vec![1], common::root());
    let given = Args::new().pos(dict("active", Value::Bool(false)));
    ops::call_method(&ctx, &line, "write", given).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    STORE.set(None);
    let changes = asked.since("");
    let again = |sql: &&String| sql.starts_with("UPDATE") && sql.contains(r#"{"total":"again"}"#);
    assert_eq!(changes.iter().filter(again).count(), 1, "{changes:?}");
}

/// A deletion makes everything be forgotten. What was held then and has no column has no
/// value any more, and is not computed while or after it is held.
#[test]
fn what_was_held_is_forgotten_with_a_deletion() {
    const METHODS: &[Method] = &[
        Method {
            model: "doc",
            name: "_shown",
            f: |ctx, args| {
                ops::setattr(ctx, &args.pos[0], "shown", Value::str("computed"))?;
                Ok(Value::None)
            },
        },
        Method {
            model: "doc",
            name: "search",
            f: |_, _| Ok(docs(&[])),
        },
    ];
    let (_, store, ctx) = open_with(METHODS);
    let shown = || ops::attr(&ctx, &docs(&[1]), "shown").unwrap();
    assert!(shown().py_eq(&Value::str("computed")));
    store
        .protecting("doc", &[1], &["shown".into()], || {
            ops::setattr(&ctx, &docs(&[1]), "shown", Value::str("given"))?;
            assert!(shown().py_eq(&Value::str("given")));
            let tag = Value::records("tag", vec![1], common::root());
            ops::call_method(&ctx, &tag, "unlink", Args::new())?;
            assert!(!shown().truthy(), "{:?}", shown());
            Ok(())
        })
        .unwrap();
    assert!(!shown().truthy(), "{:?}", shown());
}

/// What Odoo asks its registry when a text in several languages is searched.
#[test]
fn the_registry_says_what_a_search_asks_of_it() {
    let (_, _, ctx) = open_with(&[]);
    let env = ops::attr(&ctx, &docs(&[]), "env").unwrap();
    let registry = ops::attr(&ctx, &env, "registry").unwrap();
    for (name, is) in [("ready", true), ("has_trigram", false)] {
        let said = ops::attr(&ctx, &registry, name).unwrap();
        assert!(said.py_eq(&Value::Bool(is)), "{name} is {said:?}");
    }
}

/// What was held when a change was made stays as it is at every step from
/// there, also when what depends on the change is searched for later.
#[test]
fn what_was_held_stays_so_beyond_the_first_step() {
    thread_local! {
        static GRAND: Flag<u8> = const { Flag::new(0) };
        static TOTALS: Flag<u8> = const { Flag::new(0) };
    }
    const METHODS: &[Method] = &[
        Method {
            model: "doc",
            name: "_found",
            f: LEADING[0].f,
        },
        // In the order of their names, by which a method is found.
        Method {
            model: "doc",
            name: "_grand",
            f: |ctx, args| {
                GRAND.set(GRAND.get() + 1);
                ops::setattr(ctx, &args.pos[0], "grand", Value::str("g"))?;
                Ok(Value::None)
            },
        },
        // The total stays what it was, so that nothing follows from computing it.
        Method {
            model: "doc",
            name: "_total",
            f: |ctx, args| {
                TOTALS.set(TOTALS.get() + 1);
                ops::setattr(ctx, &args.pos[0], "total", Value::Bool(false))?;
                Ok(Value::None)
            },
        },
        Method {
            model: "doc",
            name: "search",
            f: |_, _| Ok(docs(&[2])),
        },
        Method {
            model: "line",
            name: "_area",
            f: |ctx, args| {
                ops::setattr(ctx, &args.pos[0], "area", Value::str("x"))?;
                Ok(Value::None)
            },
        },
        // It changes the tag while what depends on the total is held.
        Method {
            model: "line",
            name: "_rank",
            f: |ctx, args| {
                let store = STORE.with(|store| store.borrow().clone()).unwrap();
                let tag = Value::records("tag", vec![1], common::root());
                let given = Args::new().pos(dict("code", Value::str("new")));
                store.protecting("doc", &[2], &["grand".into()], || {
                    ops::call_method(ctx, &tag, "write", given)
                })?;
                ops::setattr(ctx, &args.pos[0], "rank", Value::str("0"))?;
                Ok(Value::None)
            },
        },
    ];
    // A field that depends on the total, which depends on the tags found.
    let grand = "doc\tgrand\tchar\t\t\t\t\t_grand\t1\t\t\t\t\t\t\t\ttotal";
    let asked = Rc::new(Asked::default());
    let store = Store::new(Setup {
        registry: Registry::parse(&with_classes(&format!("{FIELDS}\n{grand}")), MODELS, "", "")
            .unwrap()
            .into(),
        company: 1,
        database: Some(Rc::clone(&asked) as Rc<dyn Database>),
        ..Setup::default()
    });
    let ctx = Ctx::new(store.host(), METHODS, 12).with_classes(od_generated::CLASSES);
    STORE.set(Some(store.clone()));
    let line = Value::records("line", vec![1], common::root());
    let given = Args::new().pos(dict("active", Value::Bool(false)));
    ops::call_method(&ctx, &line, "write", given).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    STORE.set(None);
    // The total was computed again, and what was held was not.
    assert_eq!((TOTALS.get(), GRAND.get()), (1, 0));
}

#[test]
fn an_external_id_is_looked_up() {
    let (_, store, _) = open();
    let find = |name: &str, more: fn(Args) -> Args| {
        let found = store.env_attr(&store.env(), "ref").unwrap();
        let ctx = Ctx::new(store.host(), &[], 12);
        call::call(&ctx, &found, more(Args::new().pos(Value::str(name))))
    };
    assert!(find("m.known", |args| args).unwrap().py_eq(&docs(&[2])));
    for (name, why) in [
        ("m.other", "External ID not found in the system: m.other"),
        (
            "m.deleted",
            "No record found for unique ID m.deleted. It may have been deleted.",
        ),
    ] {
        assert_eq!(&*find(name, |args| args).unwrap_err().message, why);
        let quiet: [fn(Args) -> Args; 2] = [
            |args| args.pos(Value::Bool(false)),
            |args| args.kw("raise_if_not_found", Value::Bool(false)),
        ];
        for quiet in quiet {
            assert!(find(name, quiet).unwrap().is_none());
        }
    }
}

/// A relation with a domain is read with a search, and what the domain leaves
/// out stays linked.
#[test]
fn a_relation_shows_what_its_domain_says() {
    const METHODS: &[Method] = &[Method {
        model: "tag",
        name: "search",
        f: |ctx, args| {
            let shown = ruff_python_polyfill::format::repr;
            assert_eq!(
                shown(&args.pos[1]),
                "[('id', 'in', [1, 2]), ('code', '=', 'kind')]"
            );
            let context = ops::attr(ctx, &ops::attr(ctx, &args.pos[0], "env")?, "context")?;
            for (key, value) in [("active_test", "False"), ("lang", "'x'")] {
                let known = ops::getitem(ctx, &context, &Value::str(key))?;
                assert_eq!(shown(&known), value, "{key}");
            }
            Ok(Value::records("tag", vec![2], common::root()))
        },
    }];
    let (asked, store, ctx) = open_with(METHODS);
    let kinds = ops::getitem(&ctx, &docs(&[1]), &Value::str("kinds")).unwrap();
    assert!(
        matches!(&kinds, Value::Records(r) if *r.ids == [2]),
        "{kinds:?}"
    );
    store.flush_all(&ctx, &store.env()).unwrap();
    let statements = asked.statements.borrow();
    let is_change = |sql: &&String| !sql.starts_with("SELECT");
    assert_eq!(
        statements.iter().filter(is_change).count(),
        0,
        "{statements:?}"
    );
}

/// The same record has a text for each language that somebody reads.
#[test]
fn a_text_is_that_of_the_language() {
    let (asked, store, ctx) = open();
    let name = |context: Value| {
        let args = Args::new().pos(context);
        let read = ops::call_method(&ctx, &docs(&[1]), "with_context", args).unwrap();
        let name = ops::getitem(&ctx, &read, &Value::str("name")).unwrap();
        ruff_python_polyfill::format::repr(&name)
    };
    let reads = |language: &str| dict("lang", Value::str(language));
    assert_eq!(name(reads("fr_FR")), "'Vieux'");
    assert_eq!(name(reads("en_US")), "'Old'");
    assert_eq!(name(reads("fr_FR")), "'Vieux'");
    assert_eq!(name(dict("lang", Value::Bool(false))), "'Old'");
    let all = asked.since("");
    let asks = all.iter().filter(|sql| sql.contains("fr_FR")).count();
    assert_eq!(asks, 1, "{all:?}");
    store.flush_all(&ctx, &store.env()).unwrap();
    assert!(asked.since("UPDATE").is_empty());
}

/// A change in one language leaves the others as they are.
#[test]
fn a_text_keeps_its_other_languages() {
    let (asked, store, ctx) = open();
    write(&ctx, &[1], "name", Value::str("New")).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    let written = asked.since("UPDATE").join("\n");
    for text in ["New", "Vieux"] {
        assert!(written.contains(text), "{text}: {written}");
    }
    assert!(!written.contains("Old"), "{written}");
}

/// What is written in one language after another is all kept, and a language without a text of
/// its own has the new one of the others.
#[test]
fn texts_of_several_languages_are_written_after_each_other() {
    let (asked, store, ctx) = open();
    let of = |language: &str| {
        let context = Args::new().pos(dict("lang", Value::str(language)));
        ops::call_method(&ctx, &docs(&[1]), "with_context", context).unwrap()
    };
    let given = |text: &str| Args::new().pos(dict("name", Value::str(text)));
    ops::call_method(&ctx, &of("fr_FR"), "write", given("Nouveau")).unwrap();
    ops::call_method(&ctx, &of("en_US"), "write", given("New")).unwrap();
    let name = |language| ops::getitem(&ctx, &of(language), &Value::str("name")).unwrap();
    assert!(name("fr_FR").py_eq(&Value::str("Nouveau")));
    assert!(name("en_US").py_eq(&Value::str("New")));
    store.flush_all(&ctx, &store.env()).unwrap();
    let written = asked.since("UPDATE");
    let written: Vec<_> = written.iter().filter(|s| s.starts_with("UPDATE")).collect();
    assert!(written[0].contains("Nouveau"), "{written:?}");
    assert!(written[1].contains("New\""), "{written:?}");
}

/// A text that is taken away is so in every language, also in one that was changed or read
/// before.
#[test]
fn no_text_is_none_in_all_languages() {
    let (asked, store, ctx) = open();
    let context = Args::new().pos(dict("lang", Value::str("fr_FR")));
    let french = ops::call_method(&ctx, &docs(&[1]), "with_context", context).unwrap();
    let given = Args::new().pos(dict("name", Value::str("Nouveau")));
    ops::call_method(&ctx, &french, "write", given).unwrap();
    write(&ctx, &[1], "name", Value::Bool(false)).unwrap();
    let name = ops::getitem(&ctx, &french, &Value::str("name")).unwrap();
    assert!(!name.truthy(), "{name:?}");
    store.flush_all(&ctx, &store.env()).unwrap();
    let written = asked.since("UPDATE");
    let last = written.iter().rfind(|s| s.starts_with("UPDATE")).unwrap();
    assert!(last.contains("\"name\":null"), "{last}");
}

/// A text that is due is computed, whoever reads it, and not taken from the
/// database for ever.
#[test]
fn a_text_that_is_due_is_computed_in_any_language() {
    const METHODS: &[Method] = &[Method {
        model: "doc",
        name: "_title",
        f: |ctx, args| {
            ops::setattr(ctx, &args.pos[0], "title", Value::str("Computed"))?;
            Ok(Value::None)
        },
    }];
    let (_, store, ctx) = open_with(METHODS);
    write(&ctx, &[1], "kind", Value::str("new")).unwrap();
    let context = Args::new().pos(dict("lang", Value::str("fr_FR")));
    let read = ops::call_method(&ctx, &docs(&[1]), "with_context", context).unwrap();
    let Value::Records(read) = read else {
        panic!("no record")
    };
    store.flush_all(&ctx, &read.env).unwrap();
    let title = ops::getitem(&ctx, &Value::Records(read.clone()), &Value::str("title")).unwrap();
    assert!(title.py_eq(&Value::str("Computed")));
    // The same of a new record, which has none yet.
    let (asked, _, ctx) = open_with(METHODS);
    let all = Value::records("doc", Vec::new(), Rc::clone(&read.env));
    let given = Args::new().pos(dict("code", Value::str("new")));
    let made = ops::call_method(&ctx, &all, "create", given).unwrap();
    let title = ops::getitem(&ctx, &made, &Value::str("title")).unwrap();
    assert!(title.py_eq(&Value::str("Computed")), "{title:?}");
    assert!(!asked.since("INSERT INTO doc").is_empty());
}

/// Lines have their order since they were read: what it goes by is not computed
/// for that. What is due is computed in the order of the triggers, or else as the
/// fields are declared.
#[test]
fn what_is_due_is_computed_in_its_turn() {
    thread_local! {
        static RAN: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }
    fn ran(ctx: &Ctx, args: &Args, name: &'static str) -> R {
        RAN.with_borrow_mut(|ran| ran.push(name));
        ops::setattr(ctx, &args.pos[0], name, Value::str("new"))?;
        Ok(Value::None)
    }
    const METHODS: &[Method] = &[
        Method {
            model: "line",
            name: "_area",
            f: |ctx, args| ran(ctx, &args, "area"),
        },
        Method {
            model: "line",
            name: "_rank",
            f: |ctx, args| ran(ctx, &args, "rank"),
        },
    ];
    let line = Value::records("line", vec![1], common::root());
    let ran_after = |trees: &str, names: &[&str]| {
        let trees = Triggers::parse(&format!("field\ttree\n{trees}")).unwrap();
        let (_, store, ctx) = open_in_order(METHODS, Some(Box::leak(Box::new(trees))));
        let values = dict("active", Value::Bool(false));
        for name in names {
            ops::setitem(&ctx, &values, Value::str(*name), Value::str("new")).unwrap();
        }
        ops::call_method(&ctx, &line, "write", Args::new().pos(values)).unwrap();
        store.flush_all(&ctx, &store.env()).unwrap();
        RAN.take()
    };
    let trees = "line.active\t[[\"line.area\",\"line.rank\"],[]]";
    assert_eq!(ran_after(trees, &[]), ["area", "rank"]);
    // What is written together has one order: what is due on the same record goes
    // before what is so by a relation, whichever of the two fields it is due for.
    let trees = "line.active\t[[],[[\"line.doc_id\",[[\"line.rank\"],[]]]]]\n\
                 line.kind\t[[\"line.area\"],[]]";
    assert_eq!(ran_after(trees, &["kind"]), ["area", "rank"]);

    let (_, store, ctx) = open_with(METHODS);
    let doc = Value::records("doc", vec![1], seeing_all(&store));
    let lines = || match ops::getitem(&ctx, &doc, &Value::str("lines")).unwrap() {
        Value::Records(lines) => lines.ids.to_vec(),
        other => panic!("{other:?}"),
    };
    assert_eq!(lines(), [2, 1]);
    let line = Value::records("line", vec![1], common::root());
    ops::setitem(&ctx, &line, Value::str("active"), Value::Bool(false)).unwrap();
    assert_eq!(lines(), [2, 1]);
    assert_eq!(RAN.take(), [""; 0]);
    store.flush_all(&ctx, &store.env()).unwrap();
    assert_eq!(RAN.take(), ["rank", "area"]);
}

/// The conditions on inherited fields become one on the record that has them,
/// which Odoo only turns into SQL when all that is in it is optimized too.
#[test]
fn conditions_on_inherited_fields_are_optimized_as_one() {
    let columns = "\t".repeat(18);
    let inherited = |name, rest| {
        let own = r#"{"inherited":true}"#;
        format!("\nline\t{name}\t{rest}\t\t\tdoc_id.{name}{columns}{own}")
    };
    let more = inherited("code", "char\t") + &inherited("sized", "many2one\ttag");
    let store = Store::new(Setup {
        registry: Registry::parse(&with_classes(&(FIELDS.to_owned() + &more)), MODELS, "", "")
            .unwrap()
            .into(),
        company: 1,
        database: Some(Rc::new(Asked::default())),
        ..Setup::default()
    });
    let ctx = Ctx::new(store.host(), od_generated::METHODS, 12).with_classes(od_generated::CLASSES);
    let leaf = |name: &str, value| Value::tuple(vec![Value::str(name), Value::str("="), value]);
    let domain = Value::list(vec![
        leaf("kind", Value::str("shown")),
        leaf("sized", Value::Int(9)),
        leaf("code", Value::str("a")),
    ]);
    let class = class::named(&ctx, "odoo.orm.domains.Domain").unwrap();
    let domain = call::call(&ctx, &class, Args::new().pos(domain)).unwrap();
    let lines = Value::records("line", Vec::new(), store.env());
    let args = Args::new().pos(lines);
    let domain = ops::call_method(&ctx, &domain, "optimize_full", args).unwrap();

    fn seen(ctx: &Ctx, domain: &Value, out: &mut Vec<String>) {
        let level = ops::attr(ctx, domain, "_opt_level").unwrap();
        let what = ops::attr(ctx, domain, "field_expr").unwrap_or(Value::str("&"));
        out.push(format!("{what:?} {level:?}"));
        if let Ok(Value::Tuple(children)) = ops::attr(ctx, domain, "children") {
            children.iter().for_each(|child| seen(ctx, child, out));
        }
        match ops::attr(ctx, domain, "value") {
            Ok(value) if ops::attr(ctx, &value, "_opt_level").is_ok() => seen(ctx, &value, out),
            _ => {}
        }
    }
    let mut all = Vec::new();
    seen(&ctx, &domain, &mut all);
    let full = |name: &str| format!("{name} <OptimizationLevel.FULL: 3>");
    let wanted = ["'&'", "'doc_id'", "'&'", "'code'", "'sized'", "'kind'"];
    assert_eq!(all, wanted.map(full));
}

/// A record that adds to another, as `_inherits` says.
#[test]
fn what_a_record_adds_to_is_made_and_written_with_it() {
    let tabs = |n: usize| "\t".repeat(n);
    let doc_id = format!("line\tdoc_id\tmany2one\tdoc{}1{}", tabs(5), tabs(14));
    assert!(FIELDS.contains(&doc_id));
    let code = format!("\nline\tcode\tchar{}doc_id.code{}", tabs(4), tabs(18));
    let fields = FIELDS.replace(&doc_id, &(doc_id.clone() + "\t\t{\"delegate\":true}"));
    let computed = |line: &&str| line.contains("\t_title\t") || line.contains("\t_total\t");
    let fields: Vec<&str> = fields.lines().filter(|line| !computed(line)).collect();
    let fields = fields.join("\n") + &code + "{\"inherited\":true}";
    let asked = Rc::new(Asked::default());
    let store = Store::new(Setup {
        registry: Registry::parse(&with_classes(&fields), MODELS, "", "")
            .unwrap()
            .into(),
        company: 1,
        database: Some(Rc::clone(&asked) as Rc<dyn Database>),
        ..Setup::default()
    });
    let ctx = Ctx::new(store.host(), &[], 12).with_classes(od_generated::CLASSES);
    let values = dict("code", Value::str("x"));
    for name in ["kind", "rank", "area"] {
        ops::setitem(&ctx, &values, Value::str(name), Value::str("given")).unwrap();
    }
    let all = Value::records("line", Vec::new(), store.env());
    let made = ops::call_method(&ctx, &all, "create", Args::new().pos(values)).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    let inserts = asked.since("INSERT INTO doc");
    assert!(inserts[0].contains(r#""code":"x""#), "{inserts:?}");
    let line = inserts
        .iter()
        .find(|sql| sql.starts_with("INSERT INTO line"));
    let line = line.expect("no line");
    assert!(
        line.contains(r#""doc_id":3"#) && !line.contains("code"),
        "{line}"
    );
    let values = dict("code", Value::str("y"));
    ops::call_method(&ctx, &made, "write", Args::new().pos(values)).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    let changes = asked.since("UPDATE doc");
    assert!(changes[0].contains(r#"{"code":"y"}"#), "{changes:?}");
}

/// `env.remove_to_compute` leaves a field as the database has it.
#[test]
fn what_is_not_to_be_computed_any_more_is_as_it_was() {
    let (_, store, ctx) = open();
    let line = Value::records("line", vec![1], store.env());
    ops::setitem(&ctx, &line, Value::str("active"), Value::Bool(false)).unwrap();
    let remove = store.env_attr(&store.env(), "remove_to_compute").unwrap();
    for name in ["area", "rank"] {
        let field = Value::Field(Rc::new(("line".into(), name.into())));
        call::call(&ctx, &remove, Args::new().pos(field).pos(line.clone())).unwrap();
    }
    // Nothing is compiled that could compute them.
    store.flush_all(&ctx, &store.env()).unwrap();
    let area = ops::getitem(&ctx, &line, &Value::str("area")).unwrap();
    assert!(area.py_eq(&Value::str("x")), "{area:?}");
}

/// A field that is known to be empty stays so when it is not to be computed any
/// more: the database is not asked for what it had before.
#[test]
fn what_is_known_to_be_empty_is_not_read_again() {
    let (_, store, ctx) = open();
    let line = Value::records("line", vec![1], store.env());
    ops::setitem(&ctx, &line, Value::str("area"), Value::Bool(false)).unwrap();
    ops::setitem(&ctx, &line, Value::str("active"), Value::Bool(false)).unwrap();
    let remove = store.env_attr(&store.env(), "remove_to_compute").unwrap();
    for name in ["area", "rank"] {
        let field = Value::Field(Rc::new(("line".into(), name.into())));
        call::call(&ctx, &remove, Args::new().pos(field).pos(line.clone())).unwrap();
    }
    store.flush_all(&ctx, &store.env()).unwrap();
    let area = ops::getitem(&ctx, &line, &Value::str("area")).unwrap();
    assert!(!area.truthy(), "{area:?}");
}

/// What is known of the user is added to the context of the session, and what
/// the session was given stays.
#[test]
fn a_session_learns_of_its_user() {
    let asked = Rc::new(Asked::default());
    let mut given = Dict::default();
    given.insert(Value::str("tz"), Value::str("UTC")).unwrap();
    let store = Store::new(Setup {
        registry: Registry::parse(&fields(), MODELS, "", "").unwrap().into(),
        company: 1,
        context: given,
        database: Some(Rc::clone(&asked) as Rc<dyn Database>),
        ..Setup::default()
    });
    let mut of_user = Dict::default();
    for (name, value) in [("lang", "fr_FR"), ("tz", "Europe/Paris")] {
        of_user.insert(Value::str(name), Value::str(value)).unwrap();
    }
    store.know_user(&of_user).unwrap();
    let context = store.env().context.clone();
    let has =
        |name: &str| ruff_python_polyfill::format::str(context.get(&Value::str(name)).unwrap());
    assert_eq!((has("lang"), has("tz")), ("fr_FR".into(), "UTC".into()));
}

/// A binary field without a column is an attachment: who has none has `False`,
/// what the database has of one is its value, and what the filestore has is not
/// here.
#[test]
fn a_record_without_an_attachment_has_none() {
    let (asked, store, ctx) = open();
    let of = |model: &str, id| {
        let record = Value::records(model, vec![id], store.env());
        ops::getitem(&ctx, &record, &Value::str("image"))
    };
    let none = of("tag", 1).unwrap();
    assert!(matches!(none, Value::Bool(false)), "{none:?}");
    let since = asked.since("SELECT translate");
    assert_eq!(
        since,
        ["SELECT translate(encode(db_datas, 'base64'), E'\\n', ''), store_fname FROM ir_attachment WHERE res_model = 'tag' AND res_field = 'image' AND res_id = 1 LIMIT 1"]
    );
    let here = of("doc", 1).unwrap();
    assert!(
        matches!(&here, Value::Bytes(b) if **b == *b"aGk="),
        "{here:?}"
    );
    // Without a filestore what it has is refused, and with one it is read.
    let refused = of("tag", 2).unwrap_err();
    assert_eq!(&*refused.kind, "NotLoweredError", "{refused}");
    asked.files.set(true);
    let file = of("tag", 2).unwrap();
    assert!(
        matches!(&file, Value::Bytes(b) if **b == *b"Zmk="),
        "{file:?}"
    );
    assert_eq!(
        asked.since("FILE").first().map(String::as_str),
        Some("FILE ab/abcdef")
    );
}

/// Going back from a document to what depends on it loads its lines, and is no
/// read of a list with a domain: that one is put in order when it is read.
#[test]
fn a_list_with_a_domain_is_ordered_when_it_is_read() {
    thread_local! {
        static RAN: Flag<usize> = const { Flag::new(0) };
    }
    const METHODS: &[Method] = &[Method {
        model: "line",
        name: "_rank",
        f: |ctx, args| {
            let Value::Records(lines) = &args.pos[0] else {
                panic!("no records")
            };
            for id in lines.ids.iter() {
                RAN.set(RAN.get() + 1);
                let line = Value::records("line", vec![*id], Rc::clone(&lines.env));
                ops::setattr(ctx, &line, "rank", Value::str(id.to_string()))?;
            }
            Ok(Value::None)
        },
    }];
    let rank = "\t_rank\t1\t\t\t\t\t\t\t\tactive";
    assert!(FIELDS.contains(rank));
    let fields = FIELDS.replace(rank, &format!("{rank},doc_id.code"));
    let store = Store::new(Setup {
        registry: Registry::parse(&with_classes(&fields), MODELS, "", "")
            .unwrap()
            .into(),
        company: 1,
        database: Some(Rc::new(Asked::default())),
        ..Setup::default()
    });
    let ctx = Ctx::new(store.host(), METHODS, 12).with_classes(od_generated::CLASSES);
    write(&ctx, &[1], "code", Value::str("new")).unwrap();
    assert_eq!(RAN.get(), 0);
    let lines = ops::getitem(&ctx, &docs(&[1]), &Value::str("lines")).unwrap();
    assert_eq!(ruff_python_polyfill::format::repr(&lines), "line(1, 2)");
    assert_eq!(RAN.get(), 2);
}

/// What came along with a record is read by nobody who may not: they are asked when
/// they read it, as if it were not there yet. All that came are asked about at once,
/// and one alone where not all of them may be read.
#[test]
fn what_came_along_is_not_everybodys_to_read() {
    thread_local! {
        static ASKED: RefCell<Vec<Vec<i64>>> = const { RefCell::new(Vec::new()) };
        static SAID: RefCell<&'static str> = const { RefCell::new("odoo.exceptions.AccessError") };
    }
    const METHODS: &[Method] = &[Method {
        model: "",
        name: "check_access",
        f: |ctx, args| {
            let Value::Records(of) = &args.pos[0] else {
                panic!("{:?}", args.pos);
            };
            if &*of.model == "tag" {
                ASKED.with(|all| all.borrow_mut().push(of.ids.to_vec()));
                // Whoever asks looks at the records as a superuser.
                for id in &*of.ids {
                    let one = Value::records("tag", vec![*id], common::root());
                    ops::getitem(ctx, &one, &Value::str("code"))?;
                }
            }
            match &*of.model == "tag" && (of.ids.contains(&2) || of.ids.contains(&42)) {
                true => Err(Exc::new(SAID.with(|said| *said.borrow()), "not this one")),
                false => Ok(Value::None),
            }
        },
    }];
    let (database, _store, ctx) = open_with(METHODS);
    let asked = || ASKED.with(|all| std::mem::take(&mut *all.borrow_mut()));
    let user = Rc::new(Env::default());
    let of = |model: &str, id, env: &Rc<Env>, name: &str| {
        let one = Value::records(model, vec![id], Rc::clone(env));
        ops::getitem(&ctx, &one, &Value::str(name))
    };
    of("doc", 1, &user, "tag_ids").unwrap();
    of("tag", 1, &user, "code").unwrap();
    // Both came with one statement.
    let read = |sql: &String| sql.starts_with("SELECT row_to_json") && sql.contains("FROM tag");
    let statements = || {
        database
            .statements
            .borrow()
            .iter()
            .filter(|s| read(s))
            .count()
    };
    assert_eq!((asked(), statements()), (vec![vec![1]], 1));
    // It stays so when somebody asks again.
    for _ in 0..2 {
        let refused = of("tag", 2, &user, "code").unwrap_err();
        assert_eq!(&*refused.kind, "odoo.exceptions.AccessError");
        assert_eq!(asked(), [[2]]);
    }
    of("tag", 1, &user, "code").unwrap();
    assert!(asked().is_empty());
    of("tag", 2, &common::root(), "code").unwrap();
    assert_eq!((asked(), statements()), (Vec::new(), 1));

    // One that may not be read, or is gone, is among those that came: they are asked
    // about together once, and then each on its own.
    for said in [
        "odoo.exceptions.AccessError",
        "odoo.exceptions.MissingError",
    ] {
        SAID.with(|all| *all.borrow_mut() = said);
        let (_database, _store, ctx) = open_with(METHODS);
        let of = |id| {
            let one = Value::records("tag", vec![id], Rc::clone(&user));
            ops::getitem(&ctx, &one, &Value::str("code"))
        };
        let doc = Value::records("doc", vec![9], Rc::clone(&user));
        ops::getitem(&ctx, &doc, &Value::str("tag_ids")).unwrap();
        of(41).unwrap();
        assert_eq!(asked(), [[41]]);
        of(43).unwrap();
        assert_eq!(asked(), [vec![43, 42, 44], vec![43]]);
        assert_eq!(&*of(42).unwrap_err().kind, said);
        assert_eq!(asked(), [[42]]);
        of(44).unwrap();
        assert_eq!(asked(), [[44]]);
    }
}

/// Who is no superuser is asked whether they may, where Odoo asks: before a
/// record is written, made or deleted, and before one is read that is not in
/// memory yet. A superuser is not asked.
#[test]
fn who_is_no_superuser_is_asked_whether_they_may() {
    thread_local! {
        static ASKED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }
    const METHODS: &[Method] = &[
        ASKS,
        // Nothing depends on a tag here.
        Method {
            model: "doc",
            name: "search",
            f: |_, _| Ok(Value::records("doc", Vec::new(), common::root())),
        },
    ];
    const ASKS: Method = Method {
        model: "",
        name: "check_access",
        f: |_, args| {
            let (Value::Records(of), Value::Str(operation)) = (&args.pos[0], &args.pos[1]) else {
                panic!("{:?}", args.pos);
            };
            let asked = format!("{} {:?} {operation}", of.model, of.ids);
            ASKED.with(|all| all.borrow_mut().push(asked));
            match &**operation {
                "unlink" => Err(Exc::new("odoo.exceptions.AccessError", "not this one")),
                _ => Ok(Value::None),
            }
        },
    };
    let (_, _store, ctx) = open_with(METHODS);
    let asked = || ASKED.with(|all| std::mem::take(&mut *all.borrow_mut()));
    let act = |env: Rc<Env>| {
        let tag = |ids: &[i64]| Value::records("tag", ids.to_vec(), Rc::clone(&env));
        let read = |id, name| ops::getitem(&ctx, &tag(&[id]), &Value::str(name)).unwrap();
        read(1, "code");
        read(1, "code");
        let given = || Args::new().pos(dict("code", Value::str("x")));
        ops::call_method(&ctx, &tag(&[1]), "write", given()).unwrap();
        ops::call_method(&ctx, &tag(&[]), "write", given()).unwrap();
        ops::setattr(&ctx, &tag(&[1]), "code", Value::str("y")).unwrap();
        let made = ops::call_method(&ctx, &tag(&[]), "create", given()).unwrap();
        let Value::Records(made) = made else {
            panic!("{made:?}");
        };
        (
            made.ids[0],
            ops::call_method(&ctx, &tag(&[2]), "unlink", Args::new()),
        )
    };
    let (made, deleted) = act(Rc::new(Env::default()));
    assert_eq!(&*deleted.unwrap_err().kind, "odoo.exceptions.AccessError");
    assert_eq!(
        asked(),
        [
            "tag [1] read".to_owned(),
            "tag [1] write".to_owned(),
            "tag [1] write".to_owned(),
            "tag [] create".to_owned(),
            format!("tag [{made}] create"),
            "tag [2] unlink".to_owned(),
        ]
    );
    // What one user read is in memory for the next, as in Odoo.
    let (_, deleted) = act(common::root());
    deleted.unwrap();
    assert_eq!(asked(), [""; 0]);
}

/// A write that the database refuses is made again by who made it.
#[test]
fn who_wrote_a_record_is_kept_until_it_is_written() {
    let (asked, store, ctx) = open();
    let user = Rc::new(Env {
        su: true,
        user: Some(7),
        ..Env::default()
    });
    let doc = Value::records("doc", vec![1], user);
    let entered = savepoint(&store, &ctx, false);
    let same = Args::new().pos(dict("code", Value::str("old")));
    ops::call_method(&ctx, &doc, "write", same).unwrap();
    asked.fails.set(true);
    let raised = store.flush_all(&ctx, &store.env()).unwrap_err();
    assert!(!(entered.exit)(&ctx, Some(raised)).unwrap());
    store.flush_all(&ctx, &store.env()).unwrap();
    let stamp = "UPDATE doc SET write_uid = 7, write_date = now() AT TIME ZONE 'UTC' WHERE id = 1";
    let all = asked.statements.borrow();
    let changes: Vec<&String> = all.iter().filter(|sql| sql.starts_with("UPDATE")).collect();
    assert_eq!(changes, [stamp, stamp]);
}

/// Who called `write` on a record is written with it, also when the values are
/// those that it had.
#[test]
fn who_wrote_a_record_is_written_with_it() {
    let (asked, store, ctx) = open();
    let user = Rc::new(Env {
        su: true,
        user: Some(7),
        ..Env::default()
    });
    let doc = Value::records("doc", vec![1], user);
    // The row has this code already.
    let same = Args::new().pos(dict("code", Value::str("old")));
    ops::getitem(&ctx, &doc, &Value::str("write_uid")).unwrap();
    ops::call_method(&ctx, &doc, "write", same).unwrap();
    store.flush_all(&ctx, &store.env()).unwrap();
    let changes = |asked: &Asked| {
        let all = asked.statements.borrow();
        let changes = all.iter().filter(|sql| sql.starts_with("UPDATE"));
        changes.cloned().collect::<Vec<_>>()
    };
    assert_eq!(
        changes(&asked),
        ["UPDATE doc SET write_uid = 7, write_date = now() AT TIME ZONE 'UTC' WHERE id = 1"]
    );
    // Nothing is written again of what nobody wrote since.
    store.flush_all(&ctx, &store.env()).unwrap();
    assert_eq!(changes(&asked).len(), 1);
    // Who wrote it is read again from the row, which has changed.
    let asks = asked.statements.borrow().len();
    ops::getitem(&ctx, &doc, &Value::str("write_uid")).unwrap();
    assert!(asked.statements.borrow().len() > asks);
}

/// What got another value and then the first one again is written by the session,
/// as a method does that computes a field in two steps.
#[test]
fn a_value_that_comes_back_is_a_change() {
    let (asked, store, ctx) = open();
    ops::getitem(&ctx, &docs(&[1]), &Value::str("code")).unwrap();
    let give = |code: &str| {
        let given = dict("code", Value::str(code));
        store.set(&ctx, "doc", 1, &given, &store.env()).unwrap();
        store.flush_all(&ctx, &store.env()).unwrap();
    };
    // The one that it has is none.
    give("old");
    let changes = || {
        let all = asked.statements.borrow();
        let changes = all.iter().filter(|sql| sql.starts_with("UPDATE doc"));
        changes.count()
    };
    assert_eq!(changes(), 0);
    for code in ["new", "old"] {
        let given = dict("code", Value::str(code));
        store.set(&ctx, "doc", 1, &given, &store.env()).unwrap();
    }
    store.flush_all(&ctx, &store.env()).unwrap();
    assert_eq!(changes(), 1);
    // It is noted once.
    give("old");
    assert_eq!(changes(), 1);
}

/// An addon is installed when the database says so, which it is asked once.
#[test]
fn the_database_says_which_addons_it_has() {
    let (asked, store, _) = open();
    let host = store.host();
    let has = |addon| host.installed(addon).unwrap();
    assert!(has("docs") && has("base") && !has("tags"));
    assert_eq!(asked.since("SELECT name FROM ir_module_module").len(), 1);
}

/// A form is a record that is not stored and stands for a stored one. It reads
/// what nobody gave it from that, and leads to others of its kind.
#[test]
fn a_form_stands_for_a_stored_record() {
    let (asked, _, ctx) = open_with(od_generated::METHODS);
    let form = |values: Value| {
        let given = Args::new().pos(values).kw("origin", docs(&[1]));
        ops::call_method(&ctx, &docs(&[]), "new", given).unwrap()
    };
    let one = form(dict("code", Value::str("new")));
    let get = |of: &Value, name| ops::getitem(&ctx, of, &Value::str(name)).unwrap();
    let shown = |of: &Value, name| ruff_python_polyfill::format::str(&get(of, name));
    let ids = |of: &Value| match of {
        Value::Records(r) => r.ids.to_vec(),
        other => panic!("no records: {other:?}"),
    };
    let attr = |of: &Value, name| ops::attr(&ctx, of, name).unwrap();
    // It has what it was given and keeps it; the stored one has its own.
    assert_eq!(shown(&one, "code"), "new");
    assert_eq!(shown(&docs(&[1]), "code"), "old");
    assert_eq!(shown(&one, "name"), "Old");
    // Its id is false, and known by what it stands for.
    assert!(!attr(&one, "id").truthy());
    assert!(attr(&one, "_origin").py_eq(&docs(&[1])));
    assert!(ids(&one)[0] < 0);
    // There is one such record for each stored one.
    assert!(form(Value::dict(Dict::default())).py_eq(&one));
    // Its relations lead to records like it.
    let (tags, lines) = (get(&one, "tag_ids"), get(&one, "lines"));
    // In the order of the stored ones, lines by their rank.
    for (others, of) in [(&tags, [1, 2]), (&lines, [2, 1])] {
        assert!(ids(others).iter().all(|id| *id < 0));
        assert!(attr(others, "ids").py_eq(&Value::list(of.map(Value::Int).to_vec())));
    }
    let first = ops::getitem(&ctx, &lines, &Value::Int(0)).unwrap();
    assert!(get(&first, "doc_id").py_eq(&one));
    // A tag goes by the number of the stored one, and comes back once.
    for (command, left) in [(3, &ids(&tags)[1..]), (4, &[ids(&tags)[1], ids(&tags)[0]])] {
        let command = Value::tuple(vec![Value::Int(command), Value::Int(1), Value::Int(0)]);
        ops::setitem(
            &ctx,
            &one,
            Value::str("tag_ids"),
            Value::list(vec![command]),
        )
        .unwrap();
        assert_eq!(ids(&get(&one, "tag_ids")), left);
    }
    // Either number means the same one, in whatever order the commands come.
    let (kept, tag) = (ids(&tags)[1], ids(&tags)[0]);
    for (commands, left) in [
        ([(4, 1), (3, tag)], vec![kept]),
        ([(4, tag), (3, 1)], vec![kept]),
        ([(3, tag), (4, 1)], vec![kept, tag]),
    ] {
        let command = |(command, id)| Value::tuple([command, id, 0].map(Value::Int).to_vec());
        let commands = Value::list(commands.map(command).to_vec());
        ops::setitem(&ctx, &one, Value::str("tag_ids"), commands).unwrap();
        assert_eq!(ids(&get(&one, "tag_ids")), left);
    }
    // A line that leaves it is not in its list any more, nor anywhere stored.
    ops::setitem(&ctx, &first, Value::str("doc_id"), Value::Bool(false)).unwrap();
    assert_eq!(ids(&get(&one, "lines")), ids(&lines)[1..]);
    ops::setitem(&ctx, &first, Value::str("doc_id"), one.clone()).unwrap();
    assert_eq!(ids(&get(&one, "lines")), [ids(&lines)[1], ids(&lines)[0]]);
    let changes = |sql: &String| sql.starts_with("UPDATE") || sql.starts_with("INSERT");
    assert!(!asked.statements.borrow().iter().any(changes));
}

/// What is called after a change of a field is kept by the store, which is gone
/// with whoever has it all the same.
#[test]
fn the_store_goes_with_what_it_keeps() {
    let asked = Rc::new(Asked::default());
    let registry = |models: &str| Registry::parse(&fields(), models, "", "").unwrap();
    let models = "model\torder\trec_name\tactive_name\tonchange\ndoc\tid\t\t\t{\"code\": [\"\"]}";
    let store = Store::new(Setup {
        registry: registry(models).into(),
        company: 1,
        database: Some(Rc::clone(&asked) as Rc<dyn Database>),
        ..Setup::default()
    });
    let ctx = Ctx::new(store.host(), &[], 12).with_classes(od_generated::CLASSES);
    let after = ops::attr(&ctx, &docs(&[]), "_onchange_methods").unwrap();
    let after = ops::getitem(&ctx, &after, &Value::str("code")).unwrap();
    let after = ops::getitem(&ctx, &after, &Value::Int(0)).unwrap();
    let call = || call::call(&ctx, &after, Args::new().pos(docs(&[1])));
    assert!(matches!(call(), Ok(Value::None)));
    drop((ctx, store));
    assert_eq!(Rc::strong_count(&asked), 1);
}

/// A session that is opened again asks its new database for every record, also for one
/// that was changed and not written. Who asks, and what the registry says, it knows.
#[test]
fn a_session_opened_again_knows_no_record() {
    let (first, store, ctx) = open();
    let code = |id| ops::getitem(&ctx, &docs(&[id]), &Value::str("code")).unwrap();
    let before = code(1);
    let env = store.env();
    ops::setitem(&ctx, &docs(&[1]), Value::str("code"), Value::str("new")).unwrap();
    assert!(code(1).py_eq(&Value::str("new")));
    let asks = first.statements.borrow().len();

    let second = Rc::new(Asked::default());
    assert!(store.open_again(Rc::clone(&second) as Rc<dyn Database>));
    assert!(code(1).py_eq(&before));
    assert!(!second.statements.borrow().is_empty());
    assert!(Rc::ptr_eq(&env, &store.env()));
    store.flush_all(&ctx, &store.env()).unwrap();
    let wrote = |of: &Asked| {
        of.statements
            .borrow()
            .iter()
            .any(|s| s.starts_with("UPDATE"))
    };
    assert!(!wrote(&second));
    // The first one is asked nothing more, and is let go.
    assert_eq!(first.statements.borrow().len(), asks);
    assert_eq!(Rc::strong_count(&first), 1);
}

/// Odoo's processes are told once of each cache that was cleared, when the changes are
/// written.
#[test]
fn who_keeps_the_same_is_told_with_the_changes() {
    let (asked, store, ctx) = open();
    let told = || {
        let all = asked.statements.borrow();
        let all = all.iter().filter(|sql| sql.starts_with("INSERT INTO"));
        all.cloned().collect::<Vec<_>>()
    };
    for names in [&["stable"][..], &["groups", "stable"]] {
        store.forgets(names.iter().map(|name| (*name).to_owned()));
    }
    assert!(told().is_empty());
    let signal = |name| format!("INSERT INTO \"orm_signaling_{name}\" DEFAULT VALUES");
    for _ in 0..2 {
        store.commit(&ctx, &store.env()).unwrap();
        assert_eq!(told(), ["groups", "stable"].map(signal));
    }
}

/// One that keeps a field from being computed, or has something to do before its
/// changes are final, is not opened again.
#[test]
fn a_session_that_is_not_through_is_not_opened_again() {
    let (asked, store, ctx) = open();
    let again = || store.open_again(Rc::clone(&asked) as Rc<dyn Database>);
    let entered = savepoint(&store, &ctx, false);
    drop(entered);
    assert!(again());
    let protecting = store.env_attr(&store.env(), "protecting").unwrap();
    let field = Value::Field(Rc::new(("line".into(), "area".into())));
    let line = Value::records("line", vec![1], store.env());
    let fields = Value::list(vec![field]);
    let held = call::call(&ctx, &protecting, Args::new().pos(fields).pos(line)).unwrap();
    let held = context::enter(&ctx, &held).unwrap();
    assert!(!again());
    assert!(!(held.exit)(&ctx, None).unwrap());
    assert!(again());
}

/// A list that a form was given is asked for again once something that it is
/// computed from changes.
#[test]
fn a_computed_list_of_a_form_is_computed_again() {
    let picked = "\ndoc\tpicked\tone2many\tline\tdoc_id\t\t\t_picked\t\t\t\t\t\t\t\t\tkind";
    let store = Store::new(Setup {
        registry: Registry::parse(&with_classes(&(FIELDS.to_owned() + picked)), MODELS, "", "")
            .unwrap()
            .into(),
        company: 1,
        database: Some(Rc::new(Asked::default()) as Rc<dyn Database>),
        ..Setup::default()
    });
    let ctx = Ctx::new(store.host(), od_generated::METHODS, 12).with_classes(od_generated::CLASSES);
    let lines = Value::records("line", vec![1], common::root());
    let given = Args::new()
        .pos(dict("picked", lines))
        .kw("origin", docs(&[1]));
    let one = ops::call_method(&ctx, &docs(&[]), "new", given).unwrap();
    let list = || ops::getitem(&ctx, &one, &Value::str("picked"));
    let ids = ops::attr(&ctx, &list().unwrap(), "ids").unwrap();
    assert!(ids.py_eq(&Value::list(vec![Value::Int(1)])));
    ops::setitem(&ctx, &one, Value::str("kind"), Value::str("other")).unwrap();
    // There is no such method here, which says that it was asked for.
    let asked = || list().unwrap_err().message;
    assert_eq!(asked(), "doc.picked is computed by _picked");
    // A line that comes to the document does not make a list of itself alone.
    let given = Args::new().pos(dict("doc_id", one.clone()));
    let none = Value::records("line", vec![], common::root());
    let line = ops::call_method(&ctx, &none, "new", given).unwrap();
    ops::setitem(&ctx, &line, Value::str("doc_id"), Value::Bool(false)).unwrap();
    ops::setitem(&ctx, &line, Value::str("doc_id"), one.clone()).unwrap();
    assert_eq!(asked(), "doc.picked is computed by _picked");
}

/// A document of the database is one that is safe to show, as Odoo gives it: in
/// another it stays what it is. One without anything in it is a plain text.
#[test]
fn a_document_of_the_database_is_markup() {
    let html = FIELDS.replace("doc\tcode\tchar\t", "doc\tcode\thtml\t");
    let store = Store::new(Setup {
        registry: Registry::parse(&with_classes(&html), MODELS, "", "")
            .unwrap()
            .into(),
        company: 1,
        database: Some(Rc::new(Asked::default()) as Rc<dyn Database>),
        ..Setup::default()
    });
    let ctx = Ctx::new(store.host(), &[], 12).with_classes(od_generated::CLASSES);
    let code = ops::getitem(&ctx, &docs(&[1]), &Value::str("code")).unwrap();
    assert!(
        matches!(&code, Value::Markup(text) if &**text == "old"),
        "{code:?}"
    );
}

/// Odoo searches for the lines of a list as who reads it first: a line that is not for them
/// to read is not in it, and is not for anybody who reads the same list later.
#[test]
fn a_list_has_the_lines_that_who_reads_it_first_may_read() {
    thread_local! {
        static MAY: RefCell<bool> = const { RefCell::new(true) };
    }
    const METHODS: &[Method] = &[
        Method {
            model: "",
            name: "check_access",
            f: |_, _| Ok(Value::None),
        },
        Method {
            model: "",
            name: "has_access",
            f: |_, _| Ok(Value::Bool(MAY.with(|may| *may.borrow()))),
        },
        Method {
            model: "",
            name: "_filtered_access",
            f: |_, args| {
                let Value::Records(of) = &args.pos[0] else {
                    panic!("{:?}", args.pos);
                };
                let may = of.ids.iter().copied().filter(|id| *id != 2).collect();
                Ok(Value::records(&of.model, may, Rc::clone(&of.env)))
            },
        },
    ];
    let user = Rc::new(Env::default());
    let read = |ctx: &Ctx, env: &Rc<Env>| {
        let doc = Value::records("doc", vec![1], Rc::clone(env));
        match ops::getitem(ctx, &doc, &Value::str("lines")).unwrap() {
            Value::Records(lines) => {
                let mut ids = lines.ids.to_vec();
                ids.sort_unstable();
                ids
            }
            other => panic!("{other:?}"),
        }
    };
    let (_database, _store, ctx) = open_with(METHODS);
    assert_eq!(read(&ctx, &user), [1]);
    assert_eq!(read(&ctx, &common::root()), [1]);
    let (_database, _store, ctx) = open_with(METHODS);
    assert_eq!(read(&ctx, &common::root()), [1, 2]);
    assert_eq!(read(&ctx, &user), [1, 2]);
    // Who may read no line at all is refused when one is read, and not shown an empty list.
    MAY.with(|may| *may.borrow_mut() = false);
    let (_database, _store, ctx) = open_with(METHODS);
    assert_eq!(read(&ctx, &user), [1, 2]);
}
