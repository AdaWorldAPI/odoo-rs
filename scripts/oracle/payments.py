# Pays invoices with the wizard, and makes, changes and takes back payments. Run
# by edit_odoo.py, whose names it uses.


def pay(moves):
    """As the wizard does it, with what a user may fill in."""
    Register = env["account.payment.register"].with_context(active_model="account.move", active_ids=moves.ids, allowed_company_ids=company_ids)
    journals = env["account.journal"].search([("company_id", "parent_of", company_ids[0]), ("type", "in", ("bank", "cash"))])
    amount = moves[:1].amount_residual
    values = {
        **({"journal_id": rng.choice(journals).id} if journals and rng.random() < 0.5 else {}),
        **({"payment_date": rng.choice([datetime.date.today(), datetime.date(2024, 5, 20), datetime.date(2024, 2, 1)])} if rng.random() < 0.6 else {}),
        **({"group_payment": rng.random() < 0.7} if len(moves) > 1 else {}),
        **({"communication": rng.choice(["Paid", "RF18 5390 0754 7034", False])} if rng.random() < 0.3 else {}),
        **({"currency_id": rng.choice(currencies).id} if rng.random() < 0.25 else {}),
    }
    if len(moves) == 1 and rng.random() < 0.5:
        values["amount"] = round(amount * rng.choice([0.25, 0.5, 0.99, 1.0, 1.1]), 2)
        if rng.random() < 0.5:
            difference = env["account.account"].search([("company_ids", "parent_of", company_ids), ("account_type", "in", ("expense", "income"))], limit=4)
            values.update(payment_difference_handling="reconcile", writeoff_account_id=rng.choice(difference).id, writeoff_label=rng.choice(["Write-Off", "Bank fees"]))
    attempt(lambda: Register.create(dict(values)).action_create_payments(), "paid", ["pay", moves.ids, {k: plain(v) for k, v in values.items()}])


def payment_step(payment):
    what = rng.choice(["post", "post", "draft", "cancel", "validate", "reject", "change", "change", "unlink"])
    own = payment.with_context(allowed_company_ids=company_ids)
    if what == "change":
        values = rng.choice([{"amount": rng.choice([0.0, 12.5, 100.0, 1234.56])}, {"date": "2024-03-15"}, {"memo": "Changed"}, {"partner_id": rng.choice(partners).id}, {"payment_reference": "P-1"}])
        attempt(lambda: own.write(dict(values)), "payments", ["payment", [payment.id], values])
    else:
        button = {"post": own.action_post, "draft": own.action_draft, "cancel": own.action_cancel, "validate": own.action_validate, "reject": own.action_reject, "unlink": own.unlink}[what]
        attempt(button, "payments", ["payment", [payment.id], what])


for _ in range(20):
    due = env["account.move"].search([("company_id", "=", company_ids[0]), ("state", "=", "posted"), ("payment_state", "in", ("not_paid", "partial")), ("move_type", "!=", "entry"), ("id", "not in", seeded["leave"])], order="id")
    if not due:
        break
    some = rng.sample(list(due), min(len(due), rng.choice([1, 1, 1, 2, 3])))
    if rng.random() < 0.6:
        # Several are paid together that belong together.
        some = [move for move in some if (move.partner_id, move.move_type) == (some[0].partner_id, some[0].move_type)]
    pay(env["account.move"].union(*some))
for _ in range(10):
    journal = rng.choice(env["account.journal"].search([("company_id", "parent_of", company_ids[0]), ("type", "in", ("bank", "cash"))]))
    values = {
        "payment_type": rng.choice(["inbound", "outbound"]), "partner_type": rng.choice(["customer", "supplier"]), "amount": rng.choice([0.0, 10.0, 99.99, 1500.0]),
        **({"partner_id": rng.choice(partners).id} if rng.random() < 0.8 else {}),
        **({"journal_id": journal.id} if rng.random() < 0.6 else {}),
        **({"currency_id": rng.choice(currencies).id} if rng.random() < 0.3 else {}),
        **({"date": rng.choice(["2024-02-10", "2024-06-30"])} if rng.random() < 0.6 else {}),
        **({"memo": "Advance"} if rng.random() < 0.5 else {}),
    }
    attempt(lambda: env["account.payment"].with_context(allowed_company_ids=company_ids).create(dict(values)), "payments", ["payment", {"company": company_ids[0]}, values])
for _ in range(30):
    payments = env["account.payment"].search([("company_id", "=", company_ids[0])], order="id")
    if payments:
        payment_step(rng.choice(payments))
