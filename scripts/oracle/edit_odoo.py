# Changes the draft invoices of edit_seed.py through Odoo, a transaction each,
# and prints every change as od-edit takes it, after `EDIT `, with Odoo's
# message as one item more when it refused it.
#
# Run through `odoo-bin shell`. EDIT_SEEDED is what edit_seed.py printed,
# EDIT_SEED the seed.
import collections
import datetime
import json
import os
import random

import psycopg2

from odoo.exceptions import UserError, ValidationError

rng = random.Random(int(os.environ["EDIT_SEED"]) + 1)
seeded = json.loads(os.environ["EDIT_SEEDED"])
company_ids = seeded["known"]["company"][1]
# A user who is not the superuser acts as a session of that user does.
if seeded.get("user"):
    env = env(user=seeded["user"])
    env = env(context=dict(env["res.users"].context_get(), allowed_company_ids=company_ids))
else:
    env = env(context=dict(env.context, allowed_company_ids=company_ids))
globals().update({name: env[model].browse(ids) for name, (model, ids) in seeded["known"].items()})
Tax = env["account.tax"]
pool = [Tax.browse(i) for i in seeded["pool"]]
currencies = [env["res.currency"].browse(i) for i in seeded["currencies"]]
partners = [env["res.partner"].browse(i) for i in seeded["partners"]]
products = [env["product.product"].browse(i) for i in seeded["products"]]
positions = [env["account.fiscal.position"].browse(i) for i in seeded.get("positions", [])]
exec(open(os.path.join(os.environ["ORACLE"], "invoice_moves.py")).read())
exec(open(os.path.join(os.environ["ORACLE"], "note_html.py")).read())


def plain(v):
    return v.isoformat() if isinstance(v, datetime.date) else v


def sequences(before=None):
    """How far every sequence is, or those that moved set back to that."""
    env.cr.execute("SELECT string_agg(format('SELECT %L, last_value, is_called FROM %I', sequencename, sequencename), ' UNION ALL ') FROM pg_sequences WHERE schemaname = current_schema")
    env.cr.execute(env.cr.fetchone()[0])
    now = {name: state for name, *state in env.cr.fetchall()}
    for name in before or ():
        if now[name] != before[name]:
            env.cr.execute("SELECT setval(%s, %s, %s)", (name, *before[name]))
    return now


counts = {"made": 0, "created": 0, "posted": 0, "reset": 0, "cancelled": 0, "reconciled": 0, "undone": 0, "reversed": 0, "paid": 0, "payments": 0, "bank": 0, "pressed": 0, "refused": 0}


def attempt(action, what, printed):
    """Do it in a transaction of its own; what it returned, or None."""
    before = sequences()
    # A session knows nothing of what this script read to choose the action.
    env.invalidate_all()
    try:
        done = action()
        # The commit would write what is left as the superuser of the shell.
        env.flush_all()
        env.cr.commit()
        # As at the end of a request.
        env.registry.signal_changes()
    except (UserError, ValidationError, ValueError, ZeroDivisionError, psycopg2.IntegrityError) as e:
        env.cr.rollback()
        env.registry.reset_changes()
        env.invalidate_all()
        # A sequence does not roll back, and od-edit only asks it when it writes.
        sequences(before)
        env.cr.commit()
        counts["refused"] += 1
        # What the database refuses, od-edit learns from it as well, but too late
        # for the sequence.
        if not isinstance(e, psycopg2.IntegrityError):
            said = "ZeroDivisionError" if isinstance(e, ZeroDivisionError) else str(e)
            said = f"ValueError: {said}" if type(e) is ValueError else said
            print("EDIT " + json.dumps(printed + [said]))
        return None
    env.invalidate_all()
    print("EDIT " + json.dumps(printed))
    counts[what] += 1
    return done


def change(move):
    values, changes = edit(move)
    shown = {k: plain(v) for k, v in values.items()}
    if os.environ.get("EDIT_NOTES") and rng.random() < 0.3:
        # A note with the change, which stays on the invoice when it is posted,
        # and which a reversal copies.
        document = note_document(rng, note_text)
        values["narration"], shown["narration"] = note_html(document), document
    lines = move.invoice_line_ids.sorted("id").ids
    given = [[what] + ([lines[at]] if at is not None else []) + ([vals] if vals is not None else []) for what, at, vals in changes]
    write = {**values, **({"invoice_line_ids": commands(move, changes)} if changes else {})}
    attempt(lambda: move.write(write), "made", [move.id, shown, given])


def post(moves):
    attempt(lambda: moves.with_context(allowed_company_ids=company_ids).action_post(), "posted", ["post", moves.ids])


def reverse(moves, anew):
    """As the wizard for credit notes does it."""
    values = {
        **({"date": rng.choice([datetime.date.today(), datetime.date(2024, 5, 20), datetime.date(2024, 2, 1), datetime.date(2099, 1, 1)])} if rng.random() < 0.7 else {}),
        **({"reason": rng.choice(["Wrong", "Returned goods", False])} if rng.random() < 0.6 else {}),
    }
    # The form fills in the journal, which the user may change.
    journal = moves.journal_id[:1]
    if rng.random() < 0.3:
        journal = env["account.journal"].search([("company_id", "parent_of", company_ids[0]), ("type", "=" if rng.random() < 0.8 else "!=", journal.type), ("id", "!=", journal.id)], limit=1) or journal
    values["journal_id"] = journal.id
    wizard = env["account.move.reversal"].with_context(active_model="account.move", active_ids=moves.ids, allowed_company_ids=company_ids)
    attempt(lambda: wizard.create(dict(values)).reverse_moves(is_modify=anew), "reversed", ["reverse", moves.ids, {k: plain(v) for k, v in values.items()}, anew])


def go_on(move):
    """What happens to a posted invoice, or to one that was."""
    for _ in range(4):
        if move.state == "posted":
            if rng.random() < 0.25:
                return
            what = rng.choice(["reset", "reset", "reset", "cancel", "note", "change", "journal"])
        elif move.state == "cancel":
            what = rng.choice(["reset", "reset", "cancel", "note", "change"])
        else:
            what = rng.choice(["change", "change", "post", "cancel", "reset", "journal", "note"])
        own = move.with_context(allowed_company_ids=company_ids)
        if what == "change":
            change(move)
        elif what == "note":
            values = {rng.choice(["ref", "payment_reference", "invoice_origin"]): rng.choice(["Changed", "R-1", False])}
            if os.environ.get("EDIT_QUICK") and rng.random() < 0.6:
                # The total that the user expects, which posting compares.
                values = {"quick_edit_total_amount": rng.choice([0.0, move.amount_total, round(move.amount_total + 1, 2), 1234567.891, 99.5])}
            written = dict(values)
            if os.environ.get("EDIT_NOTES") and rng.random() < 0.7:
                # A note, as the document that od-edit takes and as the HTML that
                # a user's editor sends to Odoo for it.
                document = note_document(rng, note_text)
                values, written = {"narration": document}, {"narration": note_html(document)}
            attempt(lambda: move.write(written), "made", [move.id, values, []])
            if "quick_edit_total_amount" in values and move.state == "draft" and rng.random() < 0.7:
                post(move)
        elif what == "post":
            post(move)
        elif what == "journal":
            journal = env["account.journal"].search([("company_id", "parent_of", company_ids[0]), ("type", "=", move.journal_id.type), ("id", "!=", move.journal_id.id)], limit=1)
            # Its own journal once more is a change too.
            if rng.random() < 0.3:
                journal = move.journal_id
            if journal:
                values = {"journal_id": journal.id}
                attempt(lambda: move.write(dict(values)), "made", [move.id, values, []])
        elif what == "reset":
            attempt(own.button_draft, "reset", ["reset", move.ids])
        else:
            attempt(own.button_cancel, "cancelled", ["cancel", move.ids])


def note_text(rng):
    parts = ["Net 30 days", "Zahlbar innerhalb von 14 Tagen", " ", " ", "&", "<", ">", '"', "é", "€", "\xa0", "--", "https://example.com/?a=1&b=2", "<b>bold</b>", "&amp;", "a@example.com", "見積書"]
    return "".join(rng.choice(parts) for _ in range(rng.choice([0, 1, 1, 2, 3, 5])))


def account(kind, active=True):
    return env["account.account"].with_context(active_test=False).search([("company_ids", "parent_of", company_ids), ("account_type", "=", kind), ("active", "=", active)], limit=1)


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
        ({"journal_id": env["account.journal"].search([("company_id", "parent_of", company_ids[0]), ("type", "=", "purchase" if sale else "sale")], limit=1).id}, None),
        ({"auto_post": "at_date", "invoice_date": False}, None),
        ({"auto_post": "at_date", "date": "2099-01-31"}, None),
        ({"auto_post": "at_date"}, None),
        ({"invoice_date": False}, None),
        ({"invoice_date": False, "invoice_currency_rate": 1.7}, None),
    ])
    command = {"create": lambda vals: Command.create(vals), "update": lambda i, vals: Command.update(i, vals), "delete": lambda i: Command.delete(i)}
    write = {**values, **({"invoice_line_ids": [command[given[0]](*given[1:])]} if given else {})}
    attempt(lambda: move.write(write), "made", [move.id, values, [given] if given else []])


def new(vals=None):
    """An invoice from what a user fills in, with some of it left to Odoo."""
    vals = dict(vals or move_vals())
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
        go_on(move)
for _ in moves:
    move = new()
    if move and rng.random() < 0.4:
        change(move)
    if move and rng.random() < 0.4:
        drafts = env["account.move"].search([("company_id", "=", company_ids[0]), ("state", "=", "draft"), ("id", "not in", seeded["leave"] + move.ids)], order="id")
        post(move + env["account.move"].union(*rng.sample(list(drafts), min(len(drafts), rng.choice([0, 0, 1, 2])))))
        go_on(move)
# Invoices with others before and after them.
numbered = env["account.move"].search([("company_id", "=", company_ids[0]), ("name", "not in", (False, "/")), ("move_type", "!=", "entry"), ("id", "not in", seeded["leave"])], order="id")
for move in rng.sample(list(numbered), min(len(numbered), 25)):
    go_on(move)
# Invoices posted without a date, in foreign currency, some at a rate of the user's own.
foreign = env["account.move"].search([("company_id", "=", company_ids[0]), ("state", "=", "draft"), ("move_type", "in", ("out_invoice", "out_refund")), ("currency_id.active", "=", True), ("currency_id", "!=", env.company.currency_id.id), ("amount_total", ">", 0), ("id", "not in", seeded["leave"])], order="id")
for at, move in enumerate(rng.sample(list(foreign), min(len(foreign), 4))):
    for values in [{"invoice_date": False}, {"invoice_currency_rate": 1.7}][:1 + at % 2]:
        attempt(lambda: move.write(dict(values)), "made", [move.id, values, []])
    post(move)
# An invoice and what takes all or a part of it back.
REFUND = {"out_invoice": "out_refund", "in_invoice": "in_refund"}
for _ in range(8):
    vals = move_vals()
    if vals["move_type"] not in REFUND:
        continue
    pair = [new(vals), new({**vals, "move_type": REFUND[vals["move_type"]]})]
    if all(pair):
        post(pair[0] + pair[1])
        lines = (pair[0] + pair[1]).line_ids.filtered(lambda l: l.display_type == "payment_term" and l.parent_state == "posted")
        if lines and rng.random() < 0.8:
            attempt(lines.reconcile, "reconciled", ["reconcile", lines.ids])
# Journal items against each other, some more than once.
for _ in range(14):
    open_ = env["account.move.line"].search([("company_id", "=", company_ids[0]), ("parent_state", "=", "posted"), ("account_id.reconcile", "=", True), ("reconciled", "=", False)], order="id")
    for lines in open_.grouped("account_id").values():
        sides = [lines.filtered(lambda l: l.balance > 0), lines.filtered(lambda l: l.balance < 0)]
        some = env["account.move.line"].union(*[line for side in sides for line in rng.sample(list(side), min(len(side), rng.choice([1, 1, 2])))]).sorted("id")
        if len(some) > 1:
            attempt(some.reconcile, "reconciled", ["reconcile", some.ids])
    # And apart again, of one item or of all of its move.
    if rng.random() < 0.5:
        matched = env["account.move.line"].search([("company_id", "=", company_ids[0]), ("matching_number", "!=", False)], order="id")
        if matched:
            some = rng.choice(matched)
            some = rng.choice([some, some.move_id.line_ids]).sorted("id")
            attempt(some.remove_move_reconcile, "undone", ["unreconcile", some.ids])
exec(open(os.path.join(os.environ["ORACLE"], "payments.py")).read())
if os.environ.get("EDIT_BANK"):
    exec(open(os.path.join(os.environ["ORACLE"], "bank.py")).read())
# What happens to an invoice that is reconciled.
for _ in range(10):
    matched = env["account.move.line"].search([("company_id", "=", company_ids[0]), ("matching_number", "!=", False), ("move_id.move_type", "!=", "entry")], order="id").move_id
    if matched:
        go_on(rng.choice(matched))
# Reversed, alone or two at once, and once more what was.
for _ in range(14):
    moves = env["account.move"].search([("company_id", "=", company_ids[0]), ("state", "=", "posted"), ("id", "not in", seeded["leave"])], order="id")
    if moves:
        some = rng.sample(list(moves), min(len(moves), rng.choice([1, 1, 1, 2])))
        reverse(env["account.move"].union(*some), rng.random() < 0.4)
# Drafts among them are posted later, and reconciled then.
drafts = env["account.move"].search([("company_id", "=", company_ids[0]), ("state", "=", "draft"), ("reversed_entry_id", "!=", False)], order="id")
for move in drafts:
    if rng.random() < 0.6:
        post(move)
if os.environ.get("EDIT_BUTTONS"):
    exec(open(os.path.join(os.environ["ORACLE"], "press.py")).read())
print("EDITED", counts["made"], "created", counts["created"], "posted", counts["posted"], "reset", counts["reset"], "cancelled", counts["cancelled"], "reconciled", counts["reconciled"], "undone", counts["undone"], "reversed", counts["reversed"], "paid", counts["paid"], "payments", counts["payments"], "bank", counts["bank"], "pressed", counts["pressed"], "refused", counts["refused"])
