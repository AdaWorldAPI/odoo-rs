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
exec(open(os.path.join(os.environ["ORACLE"], "invoice_moves.py")).read())


def plain(v):
    return v.isoformat() if isinstance(v, datetime.date) else v


def next_line_id(set_to=None):
    if set_to is None:
        env.cr.execute("SELECT last_value, is_called FROM account_move_line_id_seq")
        return env.cr.fetchone()
    env.cr.execute("SELECT setval('account_move_line_id_seq', %s, %s)", set_to)


made = refused = 0
for move in env["account.move"].search([("company_id", "=", company_ids[0]), ("id", "not in", seeded["leave"])], order="id"):
    for _ in range(rng.choice([1, 2, 3])):
        values, changes = edit(move)
        lines = move.invoice_line_ids.sorted("id").ids
        given = [[what] + ([lines[at]] if at is not None else []) + ([vals] if vals is not None else []) for what, at, vals in changes]
        write = {**values, **({"invoice_line_ids": commands(move, changes)} if changes else {})}
        before = next_line_id()
        try:
            move.write(write)
            env.cr.commit()
        except (UserError, ValidationError, ZeroDivisionError, psycopg2.IntegrityError):
            env.cr.rollback()
            env.invalidate_all()
            # A sequence does not roll back, and od-edit is not asked to make this change.
            next_line_id(before)
            env.cr.commit()
            refused += 1
            continue
        env.invalidate_all()
        made += 1
        print("EDIT " + json.dumps([move.id, {k: plain(v) for k, v in values.items()}, given]))
print("EDITED", made, "refused", refused)
