# Creates drafts for the concurrency check: 60 for Rust posters and 20 for an
# Odoo poster, on one secured journal and one plain journal, all in one month.
# Prints `RUST ids` and `ODOO ids`.
from odoo.fields import Command

co = env.company
A = env["account.account"]
exp = A.search([("account_type", "=", "expense"), ("company_ids", "in", co.id)], limit=1)
inc = A.search([("account_type", "=", "income"), ("company_ids", "in", co.id)], limit=1)
J = env["account.journal"]
journals = [J.create({"name": c, "code": c, "type": "general", "restrict_mode_hash_table": secure}) for c, secure in (("RCH", True), ("RCP", False))]
ids = [env["account.move"].create({"move_type": "entry", "journal_id": journals[i % 2].id, "date": "2025-03-03", "line_ids": [
    Command.create({"account_id": exp.id, "name": "d", "debit": i + 1, "credit": 0}),
    Command.create({"account_id": inc.id, "name": "c", "debit": 0, "credit": i + 1})]}).id for i in range(80)]
env.cr.commit()
print("RUST", *[i for n, i in enumerate(ids) if n % 8 < 6])
print("ODOO", *[i for n, i in enumerate(ids) if n % 8 >= 6])
