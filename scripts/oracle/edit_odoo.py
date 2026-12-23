# Changes the draft invoices of edit_seed.py through Odoo, a transaction each,
# and prints every change it made as od-edit takes it, after `EDIT `.
#
# Run through `odoo-bin shell`. EDIT_SEEDED is what edit_seed.py printed,
# EDIT_SEED the seed.
import datetime
import json
import os
import random

import psycopg2

from odoo.exceptions import UserError, ValidationError

rng = random.Random(int(os.environ["EDIT_SEED"]) + 1)
seeded = json.loads(os.environ["EDIT_SEEDED"])
company_ids = seeded["known"]["company"][1]
env = env(context=dict(env.context, allowed_company_ids=company_ids))
globals().update({name: env[model].browse(ids) for name, (model, ids) in seeded["known"].items()})
Tax = env["account.tax"]
pool = [Tax.browse(i) for i in seeded["pool"]]
currencies = [env["res.currency"].browse(i) for i in seeded["currencies"]]
partners = [env["res.partner"].browse(i) for i in seeded["partners"]]
products = [env["product.product"].browse(i) for i in seeded["products"]]
exec(open(os.path.join(os.environ["ORACLE"], "invoice_moves.py")).read())


def plain(v):
    return v.isoformat() if isinstance(v, datetime.date) else v


SEQUENCES = ("account_move_id_seq", "account_move_line_id_seq")


def sequences(set_to=None):
    out = []
    for i, name in enumerate(SEQUENCES):
        if set_to is None:
            env.cr.execute(f"SELECT last_value, is_called FROM {name}")
            out.append(env.cr.fetchone())
        else:
            env.cr.execute("SELECT setval(%s, %s, %s)", (name, *set_to[i]))
    return out


counts = {"made": 0, "created": 0, "refused": 0}


def attempt(action, what):
    """Do it in a transaction of its own; what it returned, or None."""
    before = sequences()
    try:
        done = action()
        env.cr.commit()
    except (UserError, ValidationError, ZeroDivisionError, psycopg2.IntegrityError):
        env.cr.rollback()
        env.invalidate_all()
        # A sequence does not roll back, and od-edit is not asked to make this change.
        sequences(before)
        env.cr.commit()
        counts["refused"] += 1
        return None
    env.invalidate_all()
    counts[what] += 1
    return done


def change(move):
    values, changes = edit(move)
    lines = move.invoice_line_ids.sorted("id").ids
    given = [[what] + ([lines[at]] if at is not None else []) + ([vals] if vals is not None else []) for what, at, vals in changes]
    write = {**values, **({"invoice_line_ids": commands(move, changes)} if changes else {})}
    if attempt(lambda: move.write(write), "made"):
        print("EDIT " + json.dumps([move.id, {k: plain(v) for k, v in values.items()}, given]))


def new():
    """An invoice from what a user fills in, with some of it left to Odoo."""
    vals = move_vals()
    lines = vals.pop("invoice_line_ids")
    for name in ("currency_id", "invoice_payment_term_id", "invoice_cash_rounding_id", "ref", "payment_reference"):
        if rng.random() < 0.3:
            del vals[name]
    if vals["move_type"].startswith("out_") and rng.random() < 0.5:
        del vals["date"]
    move = attempt(lambda: env["account.move"].create({**vals, "invoice_line_ids": lines}), "created")
    if move:
        print("EDIT " + json.dumps([{"company": company_ids[0]}, {k: plain(v) for k, v in vals.items()}, [line[2] for line in lines]]))
    return move


moves = env["account.move"].search([("company_id", "=", company_ids[0]), ("id", "not in", seeded["leave"])], order="id")
for move in moves:
    for _ in range(rng.choice([1, 2, 3])):
        change(move)
for _ in moves:
    move = new()
    if move and rng.random() < 0.4:
        change(move)
print("EDITED", counts["made"], "created", counts["created"], "refused", counts["refused"])
