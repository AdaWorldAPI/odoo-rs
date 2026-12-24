//! A domain as SQL, for a store in front of a database.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use ruff_python_polyfill::{iter, ops, Args, Ctx, Env, Exc, Records, Set, Value, R};

use super::live::{in_english, table_of, Live};
use super::{by_name, constant, text, Store};
use crate::database::{literal, Cell};
use crate::registry::Field;

/// The condition a domain is, and the fields it reads.
struct Search<'a> {
    store: &'a Store,
    ctx: &'a Ctx,
    env: Rc<Env>,
    live: &'a Live,
    company: i64,
    active_test: bool,
    aliases: usize,
    reads: Reads,
}

const ACTIVE: &str = "active";

/// Whether a domain says itself which records it wants, archived or not.
fn asks_for_archived(domain: &Value) -> R<bool> {
    let named = |item: &Value| {
        let first = iter(item).and_then(|mut i| i.next());
        matches!((item, first), (Value::Tuple(_) | Value::List(_), Ok(Some(Value::Str(name)))) if &*name == ACTIVE)
    };
    Ok(iter(domain)?.collect()?.iter().any(named))
}

/// The fields that a search reads, by model.
type Reads = BTreeMap<String, BTreeSet<Rc<str>>>;

fn is_falsy(value: &Value) -> bool {
    matches!(value, Value::None | Value::Bool(false))
}

impl Search<'_> {
    fn alias(&mut self) -> String {
        self.aliases += 1;
        format!("t{}", self.aliases)
    }

    /// `domain` over the rows `alias` of a model.
    fn condition(&mut self, model: &str, alias: &str, domain: &Value) -> R<String> {
        let mut stack: Vec<String> = Vec::new();
        let refused = || Exc::new("ValueError", format!("Invalid domain {domain:?}"));
        for item in iter(domain)?.collect()?.iter().rev() {
            let sql = match item {
                Value::Str(op) => {
                    let first = stack.pop().ok_or_else(refused)?;
                    match &**op {
                        "!" => format!("(({first}) IS NOT TRUE)"),
                        "&" => format!("({first} AND {})", stack.pop().ok_or_else(refused)?),
                        "|" => format!("({first} OR {})", stack.pop().ok_or_else(refused)?),
                        _ => return Err(refused()),
                    }
                }
                Value::Bool(b) => b.to_string(),
                leaf => {
                    let parts = iter(leaf)?.collect()?;
                    match &*parts {
                        // `(1, '=', 1)` and `(0, '=', 1)`.
                        [Value::Int(a), Value::Str(op), Value::Int(b)] if &**op == "=" => {
                            (a == b).to_string()
                        }
                        [Value::Str(field), Value::Str(op), value] => {
                            self.leaf(model, alias, field, op, value)?
                        }
                        _ => return Err(refused()),
                    }
                }
            };
            stack.push(sql);
        }
        stack.reverse();
        Ok(if stack.is_empty() {
            "TRUE".to_owned()
        } else {
            format!("({})", stack.join(" AND "))
        })
    }

    /// The rows of a model that meet a condition, as `SELECT what`.
    fn rows(
        &mut self,
        model: &str,
        what: &str,
        condition: impl FnOnce(&mut Self, &str) -> R<String>,
    ) -> R<String> {
        let alias = self.alias();
        let condition = condition(self, &alias)?;
        let table = table_of(model);
        Ok(format!(
            "(SELECT {alias}.\"{what}\" FROM {table} {alias} WHERE {condition})"
        ))
    }

    /// ` AND` that a record is not archived, unless the context wants all.
    fn only_active(&mut self, model: &str, alias: &str) -> String {
        let field = self.store.registry().field(model, ACTIVE);
        if !self.active_test || !field.is_some_and(|f| f.stored) {
            return String::new();
        }
        let reads = self.reads.entry(model.to_owned()).or_default();
        reads.insert(ACTIVE.into());
        format!(" AND {alias}.{ACTIVE} = true")
    }

    fn leaf(&mut self, model: &str, alias: &str, path: &str, op: &str, value: &Value) -> R<String> {
        let store = self.store;
        let (name, rest) = match path.split_once('.') {
            Some((name, rest)) => (name, Some(rest)),
            None => (path, None),
        };
        if name == "id" && rest.is_none() {
            return self.compare(model, alias, "id", &Field::default(), op, value);
        }
        let field = store.known(model, name)?;
        // What is related is what it leads to.
        if !field.stored && !field.related.is_empty() {
            let mut full = field.related.join(".");
            if let Some(rest) = rest {
                full = format!("{full}.{rest}");
            }
            return self.leaf(model, alias, &full, op, value);
        }
        if let (false, false, None) = (field.stored, field.search.is_empty(), rest) {
            return self.by_method(model, alias, &field.search, op, value);
        }
        let refused = || {
            Err(Exc::not_lowered(format!(
                "the domain leaf ({path}, {op}, {value:?}) of {model}"
            )))
        };
        let reads = self.reads.entry(model.to_owned()).or_default();
        reads.insert(name.into());
        let any = |this: &mut Self, model: &str, alias: &str| match rest {
            Some(rest) => this.leaf(model, alias, rest, op, value),
            None => this.condition(model, alias, value),
        };
        // Of a list, only the records that it shows.
        let of_list = |this: &mut Self, model: &str, alias: &str| {
            let mut all = any(this, model, alias)?;
            let mut asks = match rest {
                Some(rest) => rest.split('.').next() == Some(ACTIVE),
                None => asks_for_archived(value)?,
            };
            match &field.domain {
                None => {}
                Some(Err(domain)) => {
                    return Err(Exc::not_lowered(format!("the one2many domain {domain}")))
                }
                Some(Ok(leaves)) => {
                    for (name, accepted, wanted) in leaves {
                        let accepted = accepted.iter().map(constant).collect::<R<Vec<_>>>()?;
                        let op = if *wanted { "in" } else { "not in" };
                        let own = this.leaf(model, alias, name, op, &Value::list(accepted))?;
                        all = format!("{all} AND {own}");
                        asks |= name == ACTIVE;
                    }
                }
            }
            Ok(if asks {
                all
            } else {
                all + &this.only_active(model, alias)
            })
        };
        let is_any = rest.is_some() || op == "any" || op == "not any";
        let negated = |sql: String| match op {
            "not any" if rest.is_none() => format!("({sql}) IS NOT TRUE"),
            _ => sql,
        };
        let comodel = field.comodel.as_str();
        match (field.kind.as_str(), &field.relation) {
            ("one2many", _) => {
                let inverse = store.known(comodel, &field.inverse_name)?;
                if !inverse.stored || !is_any {
                    return refused();
                }
                let reads = self.reads.entry(comodel.to_owned()).or_default();
                reads.insert(field.inverse_name.as_str().into());
                let rows = self.rows(comodel, &field.inverse_name, |this, x| {
                    of_list(this, comodel, x)
                })?;
                Ok(negated(format!("{alias}.id IN {rows}")))
            }
            ("many2many", Some((table, one, other))) => {
                let with = |inner: &str| {
                    format!(
                        "EXISTS (SELECT 1 FROM {table} r WHERE r.{one} = {alias}.id AND r.{other} IN {inner})"
                    )
                };
                if is_any {
                    let rows = self.rows(comodel, "id", |this, x| of_list(this, comodel, x))?;
                    return Ok(negated(with(&rows)));
                }
                let none =
                    format!("NOT EXISTS (SELECT 1 FROM {table} r WHERE r.{one} = {alias}.id)");
                let given = match value {
                    Value::List(_) | Value::Tuple(_) | Value::Set(_) | Value::FrozenSet(_) => {
                        iter(value)?.collect()?
                    }
                    value => vec![value.clone()],
                };
                let empty = given.iter().any(is_falsy);
                let ids: Vec<String> = given
                    .iter()
                    .filter(|v| !is_falsy(v))
                    .map(literal)
                    .collect::<R<_>>()?;
                let mut either = Vec::new();
                if empty {
                    either.push(none);
                }
                if !ids.is_empty() {
                    either.push(with(&format!("({})", ids.join(", "))));
                }
                let found = if either.is_empty() {
                    "FALSE".to_owned()
                } else {
                    format!("({})", either.join(" OR "))
                };
                match op {
                    "=" | "in" => Ok(found),
                    "!=" | "not in" => Ok(format!("NOT {found}")),
                    _ => refused(),
                }
            }
            ("many2one", _) if field.stored && !field.company_dependent => {
                if is_any {
                    let rows = self.rows(comodel, "id", |this, x| any(this, comodel, x))?;
                    return Ok(negated(format!("{alias}.\"{name}\" IN {rows}")));
                }
                self.compare(model, alias, name, field, op, value)
            }
            (_, None) if field.stored && !is_any => {
                self.compare(model, alias, name, field, op, value)
            }
            _ => refused(),
        }
    }

    /// The condition that the search method of a field makes of one on it. It
    /// may know only an operator or only its opposite.
    fn by_method(
        &mut self,
        model: &str,
        alias: &str,
        method: &str,
        op: &str,
        value: &Value,
    ) -> R<String> {
        let is_many = matches!(value, Value::List(_) | Value::Tuple(_) | Value::Set(_));
        let (op, value) = match op {
            "=" | "!=" => {
                let values = if is_many {
                    iter(value)?.collect()?
                } else {
                    vec![value.clone()]
                };
                let op = if op == "=" { "in" } else { "not in" };
                (op, Value::set(Set::collect(values)?))
            }
            "in" | "not in" => (op, Value::set(Set::collect(iter(value)?.collect()?)?)),
            op => (op, value.clone()),
        };
        let own = format!("{model}.{method}");
        let search = self
            .ctx
            .method(model, method)
            .ok_or_else(|| Exc::not_lowered(own.as_str()))?;
        let records = Value::records(model, Vec::new(), Rc::clone(&self.env));
        let ask = |op: &str| -> R<Option<Value>> {
            let args = Args::new().pos(records.clone()).pos(Value::str(op));
            let domain = (search.f)(self.ctx, args.pos(value.clone()))?;
            let unknown = ops::is(&domain, &Value::Builtin("NotImplemented"));
            Ok((!unknown).then_some(domain))
        };
        if let Some(domain) = ask(op)? {
            return self.condition(model, alias, &domain);
        }
        let opposite = match op {
            "in" => "not in",
            "not in" => "in",
            _ => return Err(Exc::not_lowered(format!("{own}({op:?})"))),
        };
        match ask(opposite)? {
            Some(domain) => {
                let condition = self.condition(model, alias, &domain)?;
                Ok(format!("(({condition}) IS NOT TRUE)"))
            }
            None => Err(Exc::not_lowered(format!("{own}({op:?})"))),
        }
    }

    fn compare(
        &self,
        model: &str,
        alias: &str,
        name: &str,
        field: &Field,
        op: &str,
        value: &Value,
    ) -> R<String> {
        let kind = field.kind.as_str();
        let column = if field.company_dependent {
            return Err(Exc::not_lowered(format!(
                "a search by {name}, kept by company {}",
                self.company
            )));
        } else {
            match self.live.columns(model)? {
                Some(columns) => in_english(columns, alias, name, field),
                None => return Err(Exc::not_lowered(format!("a search of {model}"))),
            }
        };
        let is_number = matches!(kind, "integer" | "float" | "monetary");
        let is_text = matches!(kind, "char" | "text" | "html" | "selection");
        // What a field without a value is taken for.
        let nothing = || match kind {
            "boolean" => format!("({column} IS NULL OR {column} = false)"),
            "char" | "text" | "html" => format!("({column} IS NULL OR {column} = '')"),
            _ if is_number => format!("({column} IS NULL OR {column} = 0)"),
            _ => format!("{column} IS NULL"),
        };
        let equal = |value: &Value| -> R<String> {
            Ok(match value {
                v if is_falsy(v) => nothing(),
                Value::Int(0) | Value::Float(0.0) if is_number => nothing(),
                Value::Str(s) if s.is_empty() && is_text => nothing(),
                Value::Records(r) => match r.ids.first() {
                    Some(id) => format!("{column} = {id}"),
                    None => nothing(),
                },
                v => format!("{column} = {}", literal(v)?),
            })
        };
        let one_of = |value: &Value| -> R<String> {
            let mut either = Vec::new();
            let mut plain = Vec::new();
            for v in iter(value)?.collect()? {
                match v {
                    Value::Int(i) if i != 0 => plain.push(literal(&v)?),
                    Value::Str(ref s) if !s.is_empty() => plain.push(literal(&v)?),
                    v => either.push(equal(&v)?),
                }
            }
            if !plain.is_empty() {
                either.push(format!("{column} IN ({})", plain.join(", ")));
            }
            Ok(if either.is_empty() {
                "FALSE".to_owned()
            } else {
                format!("({})", either.join(" OR "))
            })
        };
        let is_list = matches!(
            value,
            Value::List(_) | Value::Tuple(_) | Value::Set(_) | Value::FrozenSet(_)
        );
        Ok(match op {
            "=" if !is_list => equal(value)?,
            "!=" if !is_list => format!("({} IS NOT TRUE)", equal(value)?),
            "=" | "in" => one_of(value)?,
            "!=" | "not in" => format!("({} IS NOT TRUE)", one_of(value)?),
            "<" | ">" | "<=" | ">=" => {
                let bound = literal(value)?;
                let compared = format!("{column} {op} {bound}");
                if is_number {
                    format!("({compared} OR ({column} IS NULL AND 0 {op} {bound}))")
                } else {
                    compared
                }
            }
            "=like" => format!("{column} LIKE {}", literal(value)?),
            "=ilike" => format!("{column} ILIKE {}", literal(value)?),
            "parent_of" | "child_of" if kind == "many2one" || name == "id" => {
                let model = if name == "id" {
                    return Err(Exc::not_lowered("the relatives of ids"));
                } else {
                    &field.comodel
                };
                let table = table_of(model);
                let columns = self.live.columns(model)?;
                if !columns.is_some_and(|c| c.contains_key("parent_path")) {
                    return Err(Exc::not_lowered(format!(
                        "the relatives in {model}, which has no paths"
                    )));
                }
                let ids = match value {
                    Value::Records(r) => r.ids.iter().map(|id| Value::Int(*id)).collect(),
                    Value::Int(_) => vec![value.clone()],
                    v => iter(v)?.collect()?,
                };
                let ids: Vec<String> = ids
                    .iter()
                    .filter(|v| !is_falsy(v))
                    .map(literal)
                    .collect::<R<_>>()?;
                if ids.is_empty() {
                    return Ok("FALSE".into());
                }
                let ids = ids.join(", ");
                if op == "parent_of" {
                    format!("{column} IN (SELECT unnest(string_to_array(trim(BOTH '/' FROM parent_path), '/')::int[]) FROM {table} WHERE id IN ({ids}))")
                } else {
                    format!("{column} IN (SELECT c.id FROM {table} c JOIN {table} p ON c.parent_path LIKE p.parent_path || '%' WHERE p.id IN ({ids}))")
                }
            }
            _ => {
                return Err(Exc::not_lowered(format!(
                    "the domain leaf ({name}, {op}, {value:?})"
                )))
            }
        })
    }
}

impl Store {
    /// Write out what a search reads.
    fn flush_read(&self, ctx: &Ctx, reads: Reads, env: &Rc<Env>) -> R<()> {
        for (model, names) in reads {
            let names: Vec<Rc<str>> = names.into_iter().collect();
            self.flush_fields(ctx, &model, &names, env)?;
        }
        Ok(())
    }

    /// The ids `model.search(domain, offset, limit, order)` finds in the
    /// database, or how many there are.
    pub(super) fn found(
        &self,
        ctx: &Ctx,
        live: &Live,
        records: &Records,
        domain: &Value,
        args: &Args,
        method: &str,
    ) -> R {
        let (count, fetch) = (method == "search_count", method == "search_fetch");
        let model = &*records.model;
        let test = records.env.context.get(&Value::str("active_test"));
        let mut search = Search {
            store: self,
            ctx,
            env: Rc::clone(&records.env),
            live,
            company: records.env.company.unwrap_or(self.0.company),
            active_test: test.is_none_or(Value::truthy),
            aliases: 0,
            reads: Reads::new(),
        };
        let mut condition = search.condition(model, "t0", domain)?;
        // Archived records are found only when asked for.
        if !asks_for_archived(domain)? {
            condition += &search.only_active(model, "t0");
        }
        let table = table_of(model);
        let positions: &[&str] = match (count, fetch) {
            (true, _) => &["domain", "limit"],
            (false, true) => &["domain", "field_names", "offset", "limit", "order"],
            (false, false) => &["domain", "offset", "limit", "order"],
        };
        let given = |name: &str| {
            let at = positions.iter().position(|n| *n == name);
            by_name(args, name).or_else(|| args.pos.get(at?))
        };
        let number = |name: &str| match given(name) {
            None | Some(Value::None | Value::Bool(false)) => Ok(None),
            Some(Value::Int(n)) => Ok(Some(*n)),
            Some(other) => Err(Exc::type_error(format!("{name}={other:?}"))),
        };
        if count {
            self.flush_read(ctx, search.reads, &records.env)?;
            let mut all = format!("SELECT FROM {table} t0 WHERE {condition}");
            // It says how many are looked for at most.
            if let Some(limit) = number("limit")? {
                all = format!("{all} LIMIT {limit}");
            }
            let rows = live.run(&format!("SELECT count(*) FROM ({all}) t"))?;
            return rows
                .rows
                .first()
                .and_then(|row| row.first())
                .map_or(Ok(Value::Int(0)), Cell::value);
        }
        let given = given("order").filter(|o| o.truthy());
        let order: Vec<(String, String)> = match given {
            Some(order) => {
                let mut parts = Vec::new();
                for part in text(order)?.split(',') {
                    let part = part.trim().to_lowercase();
                    let (field, how) = part.split_once(char::is_whitespace).unwrap_or((&part, ""));
                    let how = match how.trim() {
                        "" | "asc" => "",
                        "desc" => " DESC",
                        "asc nulls first" | "nulls first" => " NULLS FIRST",
                        "desc nulls last" => " DESC NULLS LAST",
                        how => return Err(Exc::not_lowered(format!("the order {how}"))),
                    };
                    parts.push((field.to_owned(), how.to_owned()));
                }
                parts
            }
            None => match self.0.registry.order(model) {
                Some(order) => {
                    let how = |down: &bool| if *down { " DESC" } else { "" }.to_owned();
                    let parts = order.iter().map(|(field, down)| (field.clone(), how(down)));
                    parts.collect()
                }
                None => return Err(Exc::not_lowered(format!("the order of {model}"))),
            },
        };
        let mut by = Vec::new();
        for (name, how) in &order {
            if name != "id" {
                let field = self.known(model, name)?;
                if !field.stored || field.is_relation() || field.company_dependent {
                    return Err(Exc::not_lowered(format!("{model} in the order of {name}")));
                }
                let reads = search.reads.entry(model.to_owned()).or_default();
                reads.insert(name.as_str().into());
            }
            let columns = live.columns(model)?;
            let column = match (columns, self.0.registry.field(model, name)) {
                (Some(columns), Some(field)) => in_english(columns, "t0", name, field),
                _ => format!("t0.\"{name}\""),
            };
            by.push(format!("{column}{how}"));
        }
        self.flush_read(ctx, search.reads, &records.env)?;
        let mut sql = format!(
            "SELECT t0.id FROM {table} t0 WHERE {condition} ORDER BY {}",
            by.join(", ")
        );
        if let Some(limit) = number("limit")? {
            sql = format!("{sql} LIMIT {limit}");
        }
        if let Some(offset) = number("offset")? {
            sql = format!("{sql} OFFSET {offset}");
        }
        let mut ids = Vec::new();
        for row in live.run(&sql)?.rows {
            match row.first() {
                Some(Cell::Int(id)) => ids.push(*id),
                other => return Err(Exc::type_error(format!("the id {other:?}"))),
            }
        }
        Ok(Value::records(model, ids, Rc::clone(&records.env)))
    }
}
