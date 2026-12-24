//! What reconciling journal items asks of the database, answered from memory.
//! How items are matched is Odoo's own, compiled.

use std::collections::BTreeSet;
use std::rc::Rc;

use od_orm::Store;
use ruff_python_polyfill::{iter, ops, Args, Ctx, Dict, Exc, Key, Records, Value, R};

use crate::{names, Invoices, LINE, MOVE};

pub(crate) const PARTIAL: &str = "account.partial.reconcile";
pub(crate) const FULL: &str = "account.full.reconcile";

fn read(ctx: &Ctx, of: &Value, name: &str) -> R {
    ops::getitem(ctx, of, &Value::str(name))
}

fn one(like: &Records, model: &str, id: i64) -> Value {
    Value::records(model, vec![id], Rc::clone(&like.env))
}

fn first(value: &Value) -> Option<i64> {
    match value {
        Value::Records(r) => r.ids.first().copied(),
        Value::Int(id) => Some(*id),
        _ => None,
    }
}

fn ids(values: &Value) -> R<Vec<i64>> {
    Ok(iter(values)?.collect()?.iter().filter_map(first).collect())
}

fn number(value: &Value) -> R<f64> {
    match value {
        Value::Float(x) => Ok(*x),
        other => Err(Exc::type_error(format!(
            "an amount that is a '{}'",
            other.type_name()
        ))),
    }
}

/// Amounts have a few decimals, and PostgreSQL adds them exactly.
fn exact(sum: f64) -> f64 {
    (sum * 1e6).round() / 1e6
}

/// The sides of a partial: its line there, and what it takes from it.
const SIDES: [(&str, &str, &str); 2] = [
    ("debit", "debit_move_id", "debit_amount_currency"),
    ("credit", "credit_move_id", "credit_amount_currency"),
];

fn bare(model: &str) -> Records {
    Records {
        model: model.into(),
        ids: Vec::new().into(),
        env: Rc::default(),
    }
}

/// `(line, side, amount, amount_currency)`: what is reconciled of the lines the
/// parameters name, for each side.
pub(crate) fn amounts(store: &Store, ctx: &Ctx, parameters: &Value) -> R<Vec<Value>> {
    let like = bare(PARTIAL);
    let mut rows = Vec::new();
    for ((side, line, amount), wanted) in SIDES.iter().zip(iter(parameters)?.collect()?) {
        for id in ids(&wanted)? {
            let (mut sum, mut in_currency, mut any) = (0.0, 0.0, false);
            for partial in store.ids(PARTIAL) {
                let partial = one(&like, PARTIAL, partial);
                if first(&read(ctx, &partial, line)?) == Some(id) {
                    sum += number(&read(ctx, &partial, "amount")?)?;
                    in_currency += number(&read(ctx, &partial, amount)?)?;
                    any = true;
                }
            }
            if any {
                rows.push(Value::tuple(vec![
                    Value::Int(id),
                    Value::str(*side),
                    Value::Float(exact(sum)),
                    Value::Float(exact(in_currency)),
                ]));
            }
        }
    }
    Ok(rows)
}

/// For each reconciled line of the moves the parameters name, what its
/// counterparts are.
pub(crate) fn counterparts(store: &Store, ctx: &Ctx, parameters: &Value) -> R<Vec<Value>> {
    let like = bare(LINE);
    let sides = [
        ("debit_move_id", "credit_move_id"),
        ("credit_move_id", "debit_move_id"),
    ];
    let mut rows = Vec::new();
    for ((own, other), wanted) in sides.into_iter().zip(iter(parameters)?.collect()?) {
        let moves = ids(&wanted)?;
        for id in store.ids(LINE) {
            let line = one(&like, LINE, id);
            let of = read(ctx, &line, "move_id")?;
            if !first(&of).is_some_and(|m| moves.contains(&m)) {
                continue;
            }
            let (mut types, mut matched, mut paid, mut bank) = (Vec::new(), true, false, false);
            for partial in store.ids(PARTIAL) {
                let partial = one(&like, PARTIAL, partial);
                if first(&read(ctx, &partial, own)?) != Some(id) {
                    continue;
                }
                let there = read(ctx, &read(ctx, &partial, other)?, "move_id")?;
                if first(&there) == first(&of) {
                    continue;
                }
                types.push(read(ctx, &there, "move_type")?);
                let payment = read(ctx, &there, "origin_payment_id")?;
                if payment.truthy() {
                    paid = true;
                    matched &= read(ctx, &payment, "is_matched")?.truthy();
                }
                bank |= read(ctx, &there, "statement_line_id")?.truthy();
            }
            if types.is_empty() {
                continue;
            }
            let account = read(ctx, &line, "account_id")?;
            let mut row = Dict::default();
            for (name, value) in [
                ("source_line_id", Value::Int(id)),
                ("source_move_id", first(&of).map_or(Value::None, Value::Int)),
                (
                    "source_line_account_type",
                    read(ctx, &account, "account_type")?,
                ),
                ("counterpart_move_types", Value::list(types)),
                ("all_payments_matched", Value::Bool(matched)),
                ("has_payment", Value::Bool(paid)),
                ("has_st_line", Value::Bool(bank)),
            ] {
                row.insert(Value::str(name), value)?;
            }
            rows.push(Value::dict(row));
        }
    }
    Ok(rows)
}

/// `account.move.line._reconciled_by_number`: the lines with the matching
/// numbers of these.
pub(crate) fn by_number(store: &Store, ctx: &Ctx, lines: &Records, _: Args) -> R {
    let mut out = Dict::default();
    let mut done = BTreeSet::new();
    let of = |id: i64| read(ctx, &one(lines, LINE, id), "matching_number");
    for id in lines.ids.iter() {
        let Value::Str(wanted) = of(*id)? else {
            continue;
        };
        if wanted.is_empty() || !done.insert(Rc::clone(&wanted)) {
            continue;
        }
        let mut same = Vec::new();
        for other in store.ids(LINE) {
            if of(other)?.py_eq(&Value::Str(Rc::clone(&wanted))) {
                same.push(other);
            }
        }
        out.insert(
            Value::Str(wanted),
            Value::records(LINE, same, Rc::clone(&lines.env)),
        )?;
    }
    Ok(Value::dict(out))
}

/// The number of a full reconcile, or `P` and that of a partial.
pub(crate) fn number_lines(store: &Store, ctx: &Ctx, rows: &Value) -> R<Vec<Value>> {
    let like = bare(LINE);
    for row in iter(rows)?.collect()? {
        let mut pair = ops::unpack(&row, 2)?;
        let (Some(Value::Int(least)), Some(lines)) = (pair.next(), pair.next()) else {
            return Err(Exc::type_error("a matching number and its lines"));
        };
        for id in ids(&lines)? {
            let full = first(&read(ctx, &one(&like, LINE, id), "full_reconcile_id")?);
            let number = full.map_or_else(|| format!("P{least}"), |full| full.to_string());
            store.load(LINE, id, "matching_number", Value::str(number));
        }
    }
    Ok(Vec::new())
}

fn update_numbers(ctx: &Ctx, like: &Records, lines: Vec<i64>) -> R<()> {
    let none = Value::records(PARTIAL, Vec::new(), Rc::clone(&like.env));
    let lines = Value::records(LINE, lines, Rc::clone(&like.env));
    ops::call_method(
        ctx,
        &none,
        "_update_matching_number",
        Args::new().pos(lines),
    )
    .map(|_| ())
}

/// `account.partial.reconcile.create`.
pub(crate) fn create_partials(store: &Store, ctx: &Ctx, partials: &Records, args: Args) -> R {
    let made = store.orm(ctx, partials, "create", args)?;
    let state = Args::new().kw("from_state", Value::str("in_process"));
    if ops::call_method(ctx, &made, "_get_to_update_payments", state)?.truthy() {
        return Err(Exc::not_lowered(
            "a payment that is paid by a reconciliation",
        ));
    }
    let mut lines = ids(&read(ctx, &made, "debit_move_id")?)?;
    for id in ids(&read(ctx, &made, "credit_move_id")?)? {
        if !lines.contains(&id) {
            lines.push(id);
        }
    }
    update_numbers(ctx, partials, lines)?;
    Ok(made)
}

/// `account.full.reconcile.create`.
pub(crate) fn create_fulls(store: &Store, ctx: &Ctx, fulls: &Records, args: Args) -> R {
    let all = args.pos.first().cloned().unwrap_or(Value::None);
    let linked = |values: &Value, name: &str| -> R<Vec<i64>> {
        let mut out = Vec::new();
        for command in iter(&read(ctx, values, name)?)?.collect()? {
            match &command {
                Value::Tuple(parts) => match &**parts {
                    [Value::Int(4), Value::Int(id), ..] => out.push(*id),
                    _ => return Err(Exc::not_lowered("a command for a full reconcile")),
                },
                _ => return Err(Exc::type_error("a command is a tuple")),
            }
        }
        Ok(out)
    };
    let (mut made, mut lines) = (Vec::new(), Vec::new());
    for values in iter(&all)?.collect()? {
        let id = store.begin(FULL);
        let full = Value::records(FULL, vec![id], Rc::clone(&fulls.env));
        for (model, name) in [
            (LINE, "reconciled_line_ids"),
            (PARTIAL, "partial_reconcile_ids"),
        ] {
            for of in linked(&values, name)? {
                store.load(model, of, "full_reconcile_id", full.clone());
                if model == LINE {
                    lines.push(of);
                }
            }
        }
        made.push(id);
    }
    if !made.is_empty() {
        update_numbers(ctx, fulls, lines)?;
    }
    Ok(Value::records(FULL, made, Rc::clone(&fulls.env)))
}

/// The note of an entry that is posted once it is stored: the first of those
/// that are posted with it, and whether they cancel the ones they reverse.
pub(crate) const POSTED: &str = "posted later";

/// `account.move.create` for the entries that reconciling makes.
pub(crate) fn entries(store: &Store, ctx: &Ctx, moves: &Records, args: Args) -> R {
    let all = args.pos.first().cloned().unwrap_or(Value::None);
    let mut made = Vec::new();
    for values in iter(&all)?.collect()? {
        let mut own = Dict::default();
        ops::update(&mut own, &values)?;
        let mut lines = Vec::new();
        for command in iter(&read(ctx, &values, "line_ids")?)?.collect()? {
            match &command {
                Value::Tuple(parts) => match &**parts {
                    [Value::Int(0), _, line] => lines.push(line.clone()),
                    _ => return Err(Exc::not_lowered("a command for the lines of an entry")),
                },
                _ => return Err(Exc::type_error("a command is a tuple")),
            }
        }
        own.map.shift_remove(&Key::new(Value::str("line_ids"))?);
        let own = Value::dict(own);
        let given = names(&own)?;
        made.push(Invoices::inside(store, ctx).create_draft(&moves.env, &own, &given, lines)?);
    }
    Ok(Value::records(MOVE, made, Rc::clone(&moves.env)))
}

/// `account.move._post`: numbers are the database's, so `pg` posts them.
pub(crate) fn post_later(store: &Store, _: &Ctx, moves: &Records, _: Args) -> R {
    let cancels = asked(moves, "move_reverse_cancel");
    for id in moves.ids.iter() {
        let batch = vec![Value::Int(moves.ids[0]), Value::Bool(cancels)];
        store.note(POSTED, *id, Value::tuple(batch));
    }
    Ok(Value::Records(Rc::new(moves.clone())))
}

/// Undo the reconciliations of journal items that a change of theirs would make
/// wrong. The account of all that are reconciled together may change.
pub(crate) fn break_changed(store: &Store, ctx: &Ctx, lines: &Records, values: &Value) -> R<()> {
    let none = Value::records(MOVE, Vec::new(), Rc::clone(&lines.env));
    let all = Value::Records(Rc::new(lines.clone()));
    let fields = ops::call_method(ctx, &all, "_get_lock_date_protected_fields", Args::new())?;
    let fields = iter(&read(ctx, &fields, "reconciliation")?)?.collect()?;
    let mut broken = Vec::new();
    for id in lines.ids.iter() {
        let line = one(lines, LINE, *id);
        let number = read(ctx, &line, "matching_number")?;
        if !number.truthy() {
            continue;
        }
        let (mut any, mut other) = (false, false);
        for field in &fields {
            let change = Args::new().pos(line.clone()).pos(values.clone());
            let change = change.pos(field.clone());
            if ops::call_method(ctx, &none, "_field_will_change", change)?.truthy() {
                any = true;
                other |= !field.py_eq(&Value::str("account_id"));
            }
        }
        let together = || -> R<bool> {
            let same = ops::getitem(ctx, &by_number(store, ctx, lines, Args::new())?, &number)?;
            Ok(ids(&same)?.iter().all(|id| lines.ids.contains(id)))
        };
        if any && (other || !together()?) {
            for side in ["matched_debit_ids", "matched_credit_ids"] {
                let partials = read(ctx, &line, side)?;
                for (_, there, _) in SIDES {
                    let item = read(ctx, &partials, there)?;
                    if read(ctx, &item, "statement_line_id")?.truthy() {
                        return Err(Exc::not_lowered("undoing what a bank statement did"));
                    }
                }
            }
            broken.push(*id);
        }
    }
    if broken.is_empty() {
        return Ok(());
    }
    let broken = Value::records(LINE, broken, Rc::clone(&lines.env));
    ops::call_method(ctx, &broken, "remove_move_reconcile", Args::new()).map(|_| ())
}

/// `account.move.line.unlink` of drafts.
pub(crate) fn delete_lines(store: &Store, ctx: &Ctx, lines: &Records, args: Args) -> R {
    let all = Value::Records(Rc::new(lines.clone()));
    if !lines.ids.is_empty() {
        ops::call_method(ctx, &all, "remove_move_reconcile", Args::new())?;
    }
    store.orm(ctx, lines, "unlink", args)
}

/// Whether the context of the records says so.
pub(crate) fn asked(records: &Records, what: &str) -> bool {
    let of = records.env.context.get(&Value::str(what));
    of.is_some_and(Value::truthy)
}

/// `account.move.search`: only for the cash basis entries of partials.
pub(crate) fn cash_basis_entries(store: &Store, ctx: &Ctx, moves: &Records, args: Args) -> R {
    let leaves = match args.pos.first() {
        Some(domain) => iter(domain)?.collect()?,
        None => Vec::new(),
    };
    let [Value::Tuple(leaf)] = &*leaves else {
        return Err(Exc::not_lowered("a search for moves"));
    };
    let [Value::Str(field), Value::Str(op), partials] = &**leaf else {
        return Err(Exc::not_lowered("a search for moves"));
    };
    if (&**field, &**op) != ("tax_cash_basis_rec_id", "in") {
        return Err(Exc::not_lowered(format!("a search for moves by {field}")));
    }
    let (partials, mut found) = (ids(partials)?, Vec::new());
    for id in store.ids(MOVE) {
        let of = first(&read(ctx, &one(moves, MOVE, id), field)?);
        if of.is_some_and(|of| partials.contains(&of)) {
            found.push(id);
        }
    }
    Ok(Value::records(MOVE, found, Rc::clone(&moves.env)))
}

/// `account.move.write`, as reversing a move uses it: with nothing but changes
/// of journal items.
pub(crate) fn write_moves(store: &Store, ctx: &Ctx, moves: &Records, args: Args) -> R {
    let Some(values) = args.pos.first() else {
        return Err(Exc::type_error("write() takes values"));
    };
    if names(values)?.iter().any(|name| &**name != "line_ids") {
        return Err(Exc::not_lowered("writing more than the lines of a move"));
    }
    let mut changes: Vec<(i64, i64, Value)> = Vec::new();
    for command in iter(&read(ctx, values, "line_ids")?)?.collect()? {
        let Value::Tuple(parts) = &command else {
            return Err(Exc::type_error("a command is a tuple"));
        };
        let [Value::Int(1), Value::Int(line), values] = &**parts else {
            return Err(Exc::not_lowered("a command for the lines of a move"));
        };
        let of = first(&read(ctx, &one(moves, LINE, *line), "move_id")?);
        changes.push((of.unwrap_or_default(), *line, values.clone()));
    }
    let frame = Invoices::inside(store, ctx);
    for id in moves.ids.iter() {
        let own = changes.iter().filter(|(of, ..)| of == id);
        let own = own.map(|(_, line, values)| (*line, values.clone()));
        frame.write_items(&moves.env, *id, own.collect())?;
    }
    Ok(Value::Bool(true))
}

/// `account.move.unlink`: nothing here deletes a move yet.
pub(crate) fn no_deletion(_: &Store, _: &Ctx, moves: &Records, _: Args) -> R {
    if moves.ids.is_empty() {
        return Ok(Value::Bool(true));
    }
    Err(Exc::not_lowered("deleting a move"))
}

/// `account.move.line.reconcile`.
pub(crate) fn all_together(store: &Store, ctx: &Ctx, lines: &Records, _: Args) -> R {
    let lines = Value::Records(Rc::new(lines.clone()));
    Invoices::inside(store, ctx).reconcile_plan(&lines, Value::list(vec![lines.clone()]))?;
    Ok(Value::None)
}

/// `account.move.line._reconcile_plan`.
pub(crate) fn plan(store: &Store, ctx: &Ctx, lines: &Records, args: Args) -> R {
    let Some(plan) = args.pos.first() else {
        return Err(Exc::type_error("_reconcile_plan() takes a plan"));
    };
    let lines = Value::Records(Rc::new(lines.clone()));
    Invoices::inside(store, ctx).reconcile_plan(&lines, plan.clone())?;
    Ok(Value::None)
}

/// `_create_tax_cash_basis_moves`: only when no tax waits for the payment.
pub(crate) fn no_cash_basis(_: &Store, ctx: &Ctx, partials: &Records, _: Args) -> R {
    let partials = Value::Records(Rc::new(partials.clone()));
    let collect = "_collect_tax_cash_basis_values";
    if ops::call_method(ctx, &partials, collect, Args::new())?.truthy() {
        return Err(Exc::not_lowered("a cash basis entry"));
    }
    Ok(Value::None)
}

/// `_set_draft_caba_move_vals`, likewise.
pub(crate) fn no_cash_basis_values(_: &Store, ctx: &Ctx, partials: &Records, _: Args) -> R {
    for id in partials.ids.iter() {
        let partial = one(partials, PARTIAL, *id);
        for (_, line, _) in SIDES {
            let of = read(ctx, &read(ctx, &partial, line)?, "move_id")?;
            let collect = "_collect_tax_cash_basis_values";
            if ops::call_method(ctx, &of, collect, Args::new())?.truthy() {
                return Err(Exc::not_lowered("what a cash basis entry would be"));
            }
        }
        ops::setitem(
            ctx,
            &partial,
            Value::str("draft_caba_move_vals"),
            Value::Bool(false),
        )?;
    }
    Ok(Value::None)
}
