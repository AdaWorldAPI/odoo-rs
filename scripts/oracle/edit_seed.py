# Creates and commits random draft invoices for edit_odoo.py to change.
#
# Run through `odoo-bin shell` on a database with `account` installed.
# EDIT_SEED and EDIT_CASES are the seed and how many.
import json
import os
import random

from odoo.exceptions import UserError, ValidationError

rng = random.Random(int(os.environ["EDIT_SEED"]))
exec(open(os.path.join(os.environ["ORACLE"], "invoice_pool.py")).read())
company.write(settings())
made = 0
while made < int(os.environ["EDIT_CASES"]):
    try:
        with env.cr.savepoint():
            env["account.move"].create(move_vals())
            env.flush_all()
        made += 1
    except (UserError, ValidationError, ZeroDivisionError):
        continue
# Invoices od-edit must leave alone, by what refused.tsv calls them.
def another(vals=None, **move):
    line = {"name": "Work", "price_unit": 100, "account_id": income.id, "tax_ids": [Command.set(pool[0].ids)], **(vals or {})}
    day = datetime.date(2024, 5, 1)
    return env["account.move"].create({"move_type": "out_invoice", "partner_id": partner.id, "invoice_date": day, "date": day, "invoice_line_ids": [Command.create(line)], **move})


posted, reset, numbered = another(), another(), another(name="INV/2024/05/0100")
(posted | reset).action_post()
reset.button_draft()
env["res.lang"]._activate_lang("fr_FR")
position = env["account.fiscal.position"].create({"name": "Elsewhere", "company_id": company.id})
entry = env["account.move"].create({"move_type": "entry", "date": datetime.date(2024, 5, 1), "journal_id": env["account.journal"].create({"name": "Misc", "code": "OMIS", "type": "general", "company_id": company.id}).id})
branch = {
    "not a draft": posted, "once posted": reset, "numbered already": numbered, "not an invoice": entry, "with a fiscal position": another(fiscal_position_id=position.id),
    "in another language": another(partner_id=env["res.partner"].create({"name": "Un client", "lang": "fr_FR"}).id),
}
for what, move in branch.items():
    print("LEAVE", json.dumps([what, move.id]))

# What invoice_moves.py calls by name, for the process that edits.
known = {
    "company": company, "partner": partner, "product": product, "cash": cash, "terms": terms, "analytic": analytic, "income": income, "expense": expense,
}
print("SEEDED", json.dumps({"leave": [m.id for m in branch.values()], "known": {n: [r._name, r.ids] for n, r in known.items()}, "pool": [t.id for t in pool], "currencies": [c.id for c in currencies]}))
env.cr.commit()
