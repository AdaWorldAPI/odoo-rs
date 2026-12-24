# Changes the draft invoices of edit_seed.py through Odoo, a transaction each,
# and prints every change as od-edit takes it, after `EDIT `, with Odoo's
# message as one item more when it refused it.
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


SEQUENCES = ("account_move_id_seq", "account_move_line_id_seq", "account_analytic_line_id_seq")


def sequences(set_to=None):
    out = []
    for i, name in enumerate(SEQUENCES):
        if set_to is None:
            env.cr.execute(f"SELECT last_value, is_called FROM {name}")
            out.append(env.cr.fetchone())
        else:
            env.cr.execute("SELECT setval(%s, %s, %s)", (name, *set_to[i]))
    return out


counts = {"made": 0, "created": 0, "posted": 0, "refused": 0}


def attempt(action, what, printed):
    """Do it in a transaction of its own; what it returned, or None."""
    before = sequences()
    try:
        done = action()
        env.cr.commit()
    except (UserError, ValidationError, ZeroDivisionError, psycopg2.IntegrityError) as e:
        env.cr.rollback()
        env.invalidate_all()
        # A sequence does not roll back, and od-edit only asks it when it writes.
        sequences(before)
        env.cr.commit()
        counts["refused"] += 1
        # What the database refuses, od-edit learns from it as well, but too late
        # for the sequence.
        if not isinstance(e, psycopg2.IntegrityError):
            print("EDIT " + json.dumps(printed + ["ZeroDivisionError" if isinstance(e, ZeroDivisionError) else str(e)]))
        return None
    env.invalidate_all()
    print("EDIT " + json.dumps(printed))
    counts[what] += 1
    return done


def change(move):
    values, changes = edit(move)
    lines = move.invoice_line_ids.sorted("id").ids
    given = [[what] + ([lines[at]] if at is not None else []) + ([vals] if vals is not None else []) for what, at, vals in changes]
    write = {**values, **({"invoice_line_ids": commands(move, changes)} if changes else {})}
    attempt(lambda: move.write(write), "made", [move.id, {k: plain(v) for k, v in values.items()}, given])


def post(moves):
    attempt(lambda: moves.with_context(allowed_company_ids=company_ids).action_post(), "posted", ["post", moves.ids])


def account(kind, active=True):
    return env["account.account"].with_context(active_test=False).search([("company_ids", "in", company_ids), ("account_type", "=", kind), ("active", "=", active)], limit=1)


def wrong(move):
    """A change that a constraint may refuse, by whatever name."""
    sale = move.is_sale_document(include_receipts=True)
    own = move.invoice_line_ids.filtered(lambda l: l.display_type == "product").sorted("id")
    added = (move.line_ids - move.invoice_line_ids).sorted("id")
    if not own or not added:
        return
    line, automatic = own[0].id, rng.choice(added)
    values, given = rng.choice([
        ({}, ["update", line, {"account_id": account("income", active=False).id}]),
        ({}, ["create", {"name": "Archived", "price_unit": 10.0, "account_id": account("income", active=False).id, "tax_ids": [[6, 0, []]]}]),
        ({}, ["update", line, {"account_id": account("liability_payable" if rng.random() < 0.5 else "asset_receivable").id}]),
        ({}, ["update", line, {"account_id": account("off_balance").id}]),
        ({}, ["update", line, {"deductible_amount": rng.choice([50.0, 101.0, -1.0])}]),
        ({}, ["update", automatic.id, {"balance": automatic.balance + 1}]),
        ({}, ["delete", automatic.id]),
        ({"invoice_currency_rate": rng.choice([0.0, -1.0])}, None),
        ({"journal_id": env["account.journal"].search([("company_id", "=", company_ids[0]), ("type", "=", "purchase" if sale else "sale")], limit=1).id}, None),
        ({"auto_post": "at_date", "invoice_date": False}, None),
    ])
    command = {"create": lambda vals: Command.create(vals), "update": lambda i, vals: Command.update(i, vals), "delete": lambda i: Command.delete(i)}
    write = {**values, **({"invoice_line_ids": [command[given[0]](*given[1:])]} if given else {})}
    attempt(lambda: move.write(write), "made", [move.id, values, [given] if given else []])


def new():
    """An invoice from what a user fills in, with some of it left to Odoo."""
    vals = move_vals()
    lines = vals.pop("invoice_line_ids")
    for name in ("currency_id", "invoice_payment_term_id", "invoice_cash_rounding_id", "ref", "payment_reference"):
        if rng.random() < 0.3:
            del vals[name]
    if rng.random() < 0.5:
        del vals["date"]
    printed = [{"company": company_ids[0]}, {k: plain(v) for k, v in vals.items()}, [line[2] for line in lines]]
    return attempt(lambda: env["account.move"].create({**vals, "invoice_line_ids": lines}), "created", printed)


moves = env["account.move"].search([("company_id", "=", company_ids[0]), ("id", "not in", seeded["leave"])], order="id")
for move in moves:
    for _ in range(rng.choice([1, 2, 3])):
        change(move)
    if rng.random() < 0.6:
        wrong(move)
    if rng.random() < 0.3:
        post(move)
for _ in moves:
    move = new()
    if move and rng.random() < 0.4:
        change(move)
    if move and rng.random() < 0.4:
        drafts = env["account.move"].search([("company_id", "=", company_ids[0]), ("state", "=", "draft"), ("id", "not in", seeded["leave"] + move.ids)], order="id")
        post(move + env["account.move"].union(*rng.sample(list(drafts), min(len(drafts), rng.choice([0, 0, 1, 2])))))
print("EDITED", counts["made"], "created", counts["created"], "posted", counts["posted"], "refused", counts["refused"])
