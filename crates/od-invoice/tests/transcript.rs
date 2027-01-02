//! Actions done again without a database: the fixture has what each asked
//! PostgreSQL, and what that answered, in a run whose tables Odoo's equal
//! (`scripts/oracle/edit_parity.sh`, `form_parity.sh`); `scripts/oracle/pick_actions.py` makes it
//! anew. The same actions must ask the same again,
//! word for word, and end the same way.

use std::io::Read as _;
use std::rc::Rc;

use od_invoice::transcript::Replay;
use od_invoice::{run, with_stack, Action, Context};
use od_orm::database::Database;
use ruff_python_polyfill::Date;
use serde_json::{json, Value as Json};

const ACTIONS: &[u8] = include_bytes!("fixtures/actions.ndjson.gz");

fn fixture() -> Vec<Json> {
    let mut text = String::new();
    flate2::read::GzDecoder::new(ACTIONS)
        .read_to_string(&mut text)
        .unwrap();
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn again(step: &Json) -> (String, usize) {
    let action = Action::parse(&step["action"]).unwrap();
    let context = Context {
        user: i32::try_from(step["user"].as_i64().unwrap()).unwrap(),
        today: Date::parse(step["today"].as_str().unwrap()).unwrap(),
        python_minor: u8::try_from(step["python"].as_u64().unwrap()).unwrap(),
        filestore: None,
        near: None,
        kept: None,
        servers: od_invoice::Servers::Unasked,
        sends: true,
    };
    let replay =
        Rc::new(Replay::new(step["asked"].as_array().unwrap(), step["filestore"] == true).unwrap());
    let database: Rc<dyn Database> = Rc::<Replay>::clone(&replay);
    let shown = match run(&database, context, &action) {
        Ok(ids) => format!("done\t{}", json!(ids)),
        Err(e) => e.to_string().replace('\n', " | "),
    };
    (shown, replay.left())
}

#[test]
fn every_action_asks_and_answers_as_it_did() {
    // The id of a message has the name of the machine in it, and the fixture
    // was recorded on one that has none.
    std::env::remove_var("HOSTNAME");
    let steps = fixture();
    let kinds: std::collections::BTreeSet<&str> = steps
        .iter()
        .map(|step| step["action"][0].as_str().unwrap_or("values"))
        .collect();
    let wanted = [
        "bank",
        "cancel",
        "form",
        "pay",
        "payment",
        "post",
        "press",
        "reconcile",
        "reset",
        "reverse",
        "unreconcile",
        "values",
    ];
    assert!(kinds.into_iter().eq(wanted), "{:?}", steps.len());
    // Each is a session of its own, so they are done side by side.
    let steps = std::sync::Mutex::new(steps.into_iter());
    let next = || steps.lock().unwrap().next();
    let wrong = std::sync::Mutex::new(Vec::new());
    let check = || {
        while let Some(step) = next() {
            let expected = step["answer"].as_str().unwrap().to_owned();
            let action = step["action"].to_string();
            let (shown, left) = with_stack(move || again(&step)).unwrap();
            if shown != expected || left != 0 {
                wrong.lock().unwrap().push(format!(
                    "{action}\n  {expected}\n  {shown}, {left} not asked"
                ));
            }
        }
    };
    let several = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..several {
            scope.spawn(check);
        }
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
