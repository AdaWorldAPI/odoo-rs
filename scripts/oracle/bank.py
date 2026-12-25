# Enters what a bank says: transactions and statements, changes them, matches
# them with invoices and takes that back. Run by edit_odoo.py, whose names it uses.
Transaction = env["account.bank.statement.line"].with_context(allowed_company_ids=company_ids)
Statement = env["account.bank.statement"].with_context(allowed_company_ids=company_ids)
own = [("company_id", "=", company_ids[0])]
bank_journals = env["account.journal"].search([("company_id", "parent_of", company_ids[0]), ("type", "in", ("bank", "cash"))], order="id")


def bank(of, records, what, do):
    printed = what if isinstance(what, str) else {k: plain(v) for k, v in what.items()}
    name = {Transaction._name: "transaction", Statement._name: "statement"}[of._name]
    return attempt(do, "bank", ["bank", name, {"company": company_ids[0]} if records is None else records.ids, printed])


def day():
    return rng.choice([datetime.date(2024, 3, 1), datetime.date(2024, 3, 2), datetime.date(2024, 5, 20), datetime.date(2024, 2, 1), datetime.date.today()])


def foreign(journal, amount):
    """An amount in another currency than the journal's, or in the same by mistake."""
    currency = rng.choice(currencies)
    # The journal may be of a company that the user does not act in.
    journal = journal.sudo()
    if rng.random() < 0.9 and currency == (journal.currency_id or journal.company_id.currency_id):
        return {}
    return {"foreign_currency_id": currency.id, **({"amount_currency": round(amount * rng.choice([0.5, 1.1, 130.0]), 2)} if rng.random() < 0.6 else {})}


def transaction(**vals):
    journal = rng.choice(bank_journals)
    amount = rng.choice([100.0, -100.0, 12.34, -1210.0, 0.0, 999.99])
    values = {
        **({"journal_id": journal.id} if rng.random() < 0.9 else {}),
        **({"date": day()} if rng.random() < 0.9 else {}),
        **({"amount": amount} if rng.random() < 0.95 else {}),
        "payment_ref": rng.choice(["RF18 5390", "Salary", "Invoice", False]),
        **({"partner_id": rng.choice(partners).id} if rng.random() < 0.5 else {}),
        **(foreign(journal, amount) if rng.random() < 0.25 else {}),
        **({"sequence": rng.choice([1, 5, 10])} if rng.random() < 0.3 else {}),
        **({"partner_name": "Somebody", "account_number": "BE71 0961 2345 6769"} if rng.random() < 0.3 else {}),
        **({"ref": "R-1"} if rng.random() < 0.2 else {}),
        **vals,
    }
    return bank(Transaction, None, values, lambda: Transaction.create(dict(values)))


def match(line):
    """Give what is not matched yet the account of an open item, and reconcile it."""
    _liquidity, suspense, _other = line._seek_for_lines()
    items = env["account.move.line"].search([*own, ("parent_state", "=", "posted"), ("account_id.reconcile", "=", True), ("reconciled", "=", False), ("move_id", "not in", seeded["leave"]), ("account_id.account_type", "in", ("asset_receivable", "liability_payable"))], order="id")
    items = items.filtered(lambda l: (l.balance > 0) == (line.amount > 0))
    if not items or len(suspense) != 1:
        return
    item = rng.choice(items)
    values = {"line_ids": [[1, suspense.id, {"account_id": item.account_id.id, "partner_id": item.partner_id.id}]]}
    bank(Transaction, line, values, lambda: line.write(dict(values)))
    matched = line.line_ids.filtered(lambda l: l.account_id == item.account_id)
    if matched:
        both = (matched[:1] + item).sorted("id")
        attempt(both.reconcile, "reconciled", ["reconcile", both.ids])


def transaction_step(line):
    move = line.move_id
    what = rng.choice(["change", "change", "change", "match", "match", "undo", "unlink", "move"])
    if what == "change":
        values = rng.choice([
            {"amount": rng.choice([50.0, -50.0, 0.0])}, {"payment_ref": "Changed"}, {"partner_id": rng.choice(partners).id}, {"partner_id": False},
            {"date": day()}, {"sequence": 7}, {"journal_id": rng.choice(bank_journals).id}, {"foreign_currency_id": False, "amount_currency": 0.0},
            foreign(line.journal_id, line.amount) or {"ref": "R-2"}, {"amount": 75.0, "payment_ref": "Both", "partner_id": rng.choice(partners).id}, {"statement_id": False},
        ])
        bank(Transaction, line, values, lambda: line.write(dict(values)))
    elif what == "match":
        match(line)
    elif what == "undo":
        bank(Transaction, line, "undo", line.action_undo_reconciliation)
    elif what == "unlink":
        bank(Transaction, line, "unlink", line.unlink)
    else:
        name, button = rng.choice([("reset", move.button_draft), ("post", move.action_post), ("cancel", move.button_cancel)])
        attempt(button, {"reset": "reset", "post": "posted", "cancel": "cancelled"}[name], [name, move.ids])


def statement():
    journal = rng.choice(bank_journals)
    free = Transaction.search([*own, ("journal_id", "=", journal.id), ("statement_id", "=", False)], order="internal_index")
    if not free:
        return
    # Mostly those that follow each other.
    some = rng.choice([1, 2, 3, 5])
    at = rng.randrange(len(free))
    lines = free[at:at + some] if rng.random() < 0.8 else free.browse(rng.sample(free.ids, min(some, len(free))))
    values = {
        "line_ids": [[6, 0, lines.ids]],
        **({"name": "Statement 1"} if rng.random() < 0.3 else {}),
        **({"balance_start": rng.choice([0.0, 100.0])} if rng.random() < 0.3 else {}),
        **({"balance_end_real": round(sum(lines.mapped("amount")), 2)} if rng.random() < 0.4 else {}),
        **({"reference": "file.xml"} if rng.random() < 0.2 else {}),
    }
    bank(Statement, None, values, lambda: Statement.create(dict(values)))


for _ in range(25):
    transaction()
for _ in range(5):
    statement()
for _ in range(40):
    lines = Transaction.search(own, order="id")
    if lines:
        transaction_step(rng.choice(lines))
    if rng.random() < 0.15:
        statement()
    if rng.random() < 0.15:
        statements = Statement.search(own, order="id")
        transaction(**({"statement_id": rng.choice(statements).id} if statements and rng.random() < 0.6 else {}))
    if rng.random() < 0.15:
        statements = Statement.search(own, order="id")
        if statements:
            one = rng.choice(statements)
            values = rng.choice([{"balance_end_real": 10.0}, {"balance_start": 5.0}, {"name": "Renamed"}, {"date": "2024-03-31"}, None])
            if values:
                bank(Statement, one, values, lambda: one.write(dict(values)))
            else:
                bank(Statement, one, "unlink", one.unlink)
