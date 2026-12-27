//! The templates of a move's document. Odoo makes Python of a template, and that
//! is compiled here (`harvest/qweb`). A database can have changed a template or
//! an addon can add to it, so each is compared with what was compiled first.

use od_orm::Store;
use ruff_python_polyfill::{format::shown, Args, Ctx, Dict, Exc, Value, R};

/// Each template by its key: the language and the sum of its views.
const KNOWN: &str = include_str!("../../../harvest/qweb/templates.tsv");
/// How the sums are made, as the exporter does.
const SUMS: &str = include_str!("../../../scripts/oracle/templates.sql");
const NOTE: &str = "templates";

fn known() -> impl Iterator<Item = [&'static str; 3]> {
    let lines = KNOWN.lines().filter(|line| !line.starts_with('#'));
    lines.skip(1).filter_map(|line| {
        let mut cells = line.split('\t');
        Some([cells.next()?, cells.next()?, cells.next()?])
    })
}

/// `template_key(env, template)`: the key that a template is compiled under, if
/// the database has it as it was when it was compiled.
pub(crate) fn template_key(store: &Store, _: &Ctx, args: Args) -> R {
    let [Value::Env(env), template] = &*args.pos else {
        return Err(Exc::type_error("template_key() takes an environment and a key"));
    };
    let key = shown(template)?;
    let Some([_, language, sum]) = known().find(|[of, ..]| *of == &*key) else {
        return Err(Exc::not_lowered(format!("the template {key}")));
    };
    let asked = env.context.get(&Value::str("lang"));
    let asked = asked.filter(|lang| lang.truthy()).map(shown).transpose()?;
    if asked.as_ref().is_some_and(|asked| **asked != *language) {
        let asked = asked.unwrap_or_default();
        return Err(Exc::not_lowered(format!("the template {key} in {asked}")));
    }
    let sums = match store.noted(NOTE, 0) {
        Some(sums) => sums,
        None => {
            let keys = known().map(|[key, ..]| Value::str(key)).collect();
            let given = Value::list(vec![Value::list(keys), Value::str(language)]);
            let mut sums = Dict::default();
            for row in store.ask(SUMS, &given)? {
                if let [key, sum] = &*row {
                    sums.insert(key.clone(), sum.clone())?;
                }
            }
            let sums = Value::dict(sums);
            store.note(NOTE, 0, sums.clone());
            sums
        }
    };
    let now = sums.with_dict(|sums| sums.get(template).cloned());
    if now.is_none_or(|now| !now.py_eq(&Value::str(sum))) {
        return Err(Exc::not_lowered(format!(
            "the template {key}, which is another one in this database"
        )));
    }
    Ok(Value::str(&*key))
}
