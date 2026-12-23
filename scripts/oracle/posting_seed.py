# Creates account.move drafts for the posting parity check and prints the plan:
# one line `PLAN [[label, [ids]], ...]`, a post per entry.
#
# Run through `odoo-bin shell` on a database with `account` installed.
import json
from odoo.fields import Command

plan = []
usd = env.ref("base.USD")



def company(name, country="base.us", **vals):
    c = env["res.company"].create({"name": name, "country_id": env.ref(country).id, "currency_id": usd.id if country == "base.us" else env.ref("base.EUR").id})
    env.user.company_ids |= c
    env.cr.commit()  # the chart of accounts is loaded on commit
    if vals:
        c.write(vals)
    return c


class Books:
    """One company with its journals, accounts, taxes and partners."""

    def __init__(self, co):
        self.co = co
        self.env = env(context=dict(env.context, allowed_company_ids=[co.id]))
        self.partner = self.env["res.partner"].create({"name": f"{co.name} customer", "ref": "C-17"})
        self.child = self.env["res.partner"].create({"name": "Contact", "parent_id": self.partner.id})
        self.sale_tax = self.tax("sale")
        self.buy_tax = self.tax("purchase")

    def tax(self, use):
        return self.env["account.tax"].search([("type_tax_use", "=", use), ("company_id", "=", self.co.id), ("amount", ">", 0)], limit=1)

    def journal(self, kind, code=None, **vals):
        J = self.env["account.journal"]
        if code is None:
            return J.search([("type", "=", kind), ("company_id", "=", self.co.id)], limit=1)
        return J.create({"name": code, "code": code, "type": kind, "company_id": self.co.id, **vals})

    def account(self, kind, **vals):
        A = self.env["account.account"]
        if vals:
            return A.create({"account_type": kind, "company_ids": [Command.set([self.co.id])], **vals})
        return A.search([("account_type", "=", kind), ("company_ids", "in", self.co.id)], limit=1)

    def entry(self, journal, date, amount=100.1, lines=None, **vals):
        exp, inc = self.account("expense"), self.account("income")
        lines = lines if lines is not None else [
            Command.create({"account_id": exp.id, "name": "debit", "debit": amount, "credit": 0}),
            Command.create({"account_id": inc.id, "name": "credit", "debit": 0, "credit": amount}),
        ]
        return self.env["account.move"].create({"move_type": "entry", "journal_id": journal.id, "date": date, "line_ids": lines, **vals})

    def invoice(self, kind, journal, day, items=((1, 100.0),), tax=True, notes=(), **vals):
        account = self.account("expense" if kind.startswith("in_") else "income")
        taxes = (self.buy_tax if kind.startswith("in_") else self.sale_tax) if tax else self.env["account.tax"]
        lines = [Command.create({"name": f"item {i}", "quantity": q, "price_unit": p, "account_id": account.id, "tax_ids": [Command.set(taxes.ids)]}) for i, (q, p) in enumerate(items)]
        lines += [Command.create({"display_type": t, "name": n}) for t, n in notes]
        vals = {"partner_id": self.partner.id, "invoice_date": day, **vals}
        if day:
            vals.setdefault("date", day)
        return self.env["account.move"].create({"move_type": kind, "journal_id": journal.id, "invoice_line_ids": lines, **vals})


def post(label, *moves):
    plan.append([label, [m.id for m in moves]])


def scenario_plain(b, tag):
    general, sale, buy, bank = (b.journal(k) for k in ("general", "sale", "purchase", "bank"))
    secured = b.journal("general", "HSH", restrict_mode_hash_table=True)
    secured_sale = b.journal("sale", "HSL", restrict_mode_hash_table=True, refund_sequence=True)
    for date in ("2025-01-15", "2025-01-20", "2025-02-03", "2024-12-31", "2025-04-01"):
        post(f"{tag} misc {date}", b.entry(general, date))
    exp, inc, cur = b.account("expense"), b.account("income"), b.account("asset_current")
    line = lambda a, n, d, c, **kw: Command.create({"account_id": a.id, "name": n, "debit": d, "credit": c, **kw})
    post(f"{tag} hash unicode and False", b.entry(secured, "2025-01-15", lines=[line(exp, 'Gebühr "ü"\\\n\t€ 😀', 2.675, 0), line(inc, False, 0, 2.675)]))
    post(f"{tag} hash three lines", b.entry(secured, "2025-01-16", lines=[line(exp, "a", 1234567.89, 0, partner_id=b.partner.id), line(cur, "b", 0, 1000000), line(inc, "c", 0, 234567.89)]))
    post(f"{tag} hash zero", b.entry(secured, "2025-01-17", 0))
    post(f"{tag} hash batch", *[b.entry(secured, d, 7) for d in ("2025-02-20", "2025-02-10", "2025-01-30")])
    post(f"{tag} bank", b.entry(bank, "2025-03-01", 5))
    post(f"{tag} invoice", b.invoice("out_invoice", sale, "2025-01-10", [(3, 33.33), (1, 0.05)]))
    post(f"{tag} invoice may", b.invoice("out_invoice", sale, "2025-05-10"))
    post(f"{tag} invoice to a contact", b.invoice("out_invoice", sale, "2025-05-11", partner_id=b.child.id))
    post(f"{tag} refund", b.invoice("out_refund", sale, "2025-01-11", [(1, 33.33)]))
    post(f"{tag} bill", b.invoice("in_invoice", buy, "2025-02-10", [(2, 19.99)], ref="V-1"))
    post(f"{tag} vendor refund", b.invoice("in_refund", buy, "2025-02-11", [(2, 19.99)]))
    post(f"{tag} receipts", b.invoice("out_receipt", sale, "2025-06-01"), b.invoice("in_receipt", buy, "2025-06-01"))
    notes = (("line_section", "Section"), ("line_note", "Note é"))
    post(f"{tag} secured invoice with notes", b.invoice("out_invoice", secured_sale, "2025-01-10", [(7, 1.115)], notes=notes))
    post(f"{tag} secured refund", b.invoice("out_refund", secured_sale, "2025-01-12", [(1, 1.115)]))
    post(f"{tag} secured invoice batch", *[b.invoice("out_invoice", secured_sale, d) for d in ("2025-03-02", "2025-03-01")])
    receivable, payable = b.account("asset_receivable"), b.account("liability_payable")
    post(f"{tag} partner ranks from an entry", b.entry(general, "2025-01-25", lines=[line(receivable, "r", 9, 0, partner_id=b.partner.id), line(payable, "p", 0, 9, partner_id=b.child.id)]))


def scenario_references(b):
    terms = b.env["account.payment.term"].create({"name": "30/70", "line_ids": [
        Command.create({"value": "percent", "value_amount": 30, "nb_days": 0}),
        Command.create({"value": "percent", "value_amount": 70, "nb_days": 60})]})
    sale = b.journal("sale")
    post("installments", b.invoice("out_invoice", sale, "2025-02-01", [(1, 99.99)], invoice_payment_term_id=terms.id))
    post("installments with ref", b.invoice("out_invoice", sale, "2025-02-02", [(1, 99.99)], invoice_payment_term_id=terms.id, ref="PO 7"))
    post("ref", b.invoice("out_invoice", sale, "2025-02-03", ref="PO 8"))
    post("own payment reference", b.invoice("out_invoice", sale, "2025-02-04", payment_reference="+++1/2+++"))
    post("ref with a space first", b.invoice("out_invoice", sale, "2025-02-04", ref="  PO 10"))
    post("installments with a space first", b.invoice("out_invoice", sale, "2025-02-04", ref="  PO 11", invoice_payment_term_id=terms.id))
    for i, (model, kind) in enumerate([("odoo", "partner"), ("number", "invoice"), ("number", "partner"), ("euro", "invoice")]):
        j = b.journal("sale", f"RF{i}", invoice_reference_model=model, invoice_reference_type=kind)
        post(f"reference {model}/{kind}", b.invoice("out_invoice", j, "2025-02-05"))


    # The own name has no digit, so there is no reference and no label.
    plain = b.journal("sale", "RFX", invoice_reference_model="number", invoice_reference_type="invoice")
    for ref in (False, "PO 9"):
        invoice = b.invoice("out_invoice", plain, "2025-02-05", name=f"ABC{ref or ''}".replace(" 9", ""), ref=ref)
        invoice.line_ids.filtered(lambda l: l.display_type == "payment_term").name = "kept"
        post(f"no digits to refer to, ref {ref}", invoice)


def scenario_names(b):
    j = b.journal("general", "NAM")
    post("own monthly name", b.entry(j, "2025-01-05", name="NAM/2025/01/0010"))
    post("continues it", b.entry(j, "2025-01-06"))
    post("own name leaves a gap", b.entry(j, "2025-01-07", name="NAM/2025/01/0015"))
    post("own name fills before the gap", b.entry(j, "2025-01-08", name="NAM/2025/01/0014"))
    post("own name closes the gap in part", b.entry(j, "2025-01-08", name="NAM/2025/01/0012"))
    post("own name closes the gap", b.entry(j, "2025-01-08", name="NAM/2025/01/0013"))
    post("next month takes the shape", b.entry(j, "2025-02-08"))
    post("previous year takes the shape", b.entry(j, "2024-02-08"))
    for i, first in enumerate(("ENTRY-0041", "FA2025-0001-B", "2025/0007", "X/24-25/0012", "J2025.03.007x", "7", "ABC/", "Q-25-03-01")):
        j = b.journal("general", f"N{i}")
        post(f"journal starts at {first}", b.entry(j, "2025-03-05", name=first))
        for date in ("2025-03-06", "2025-04-01", "2026-01-01", "2024-12-31", "2025-03-31"):
            post(f"  after {first}: {date}", b.entry(j, date))
    drafts = [b.entry(b.journal("general", "DUP"), "2025-03-05", name="DUP/2025/03/0001") for _ in range(1)]
    post("duplicate base", *drafts)
    gaps = b.journal("general", "HOL")
    post("first of a gapped journal", b.entry(gaps, "2025-03-05", name="HOL/2025/03/0001"))
    post("own name leaves a gap behind it", b.entry(gaps, "2025-03-06", name="HOL/2025/03/0005"))
    post("follows the gap", b.entry(gaps, "2025-03-07"))
    mixed = b.journal("general", "MIX")
    post("yearly name", b.entry(mixed, "2025-01-10", name="MIX/2025/0005"))
    post("monthly name in a yearly journal", b.entry(mixed, "2025-01-20", name="MIX/2025/01/0002"))
    post("continues the yearly one", b.entry(mixed, "2025-01-15"))
    post("continues the monthly one", b.entry(mixed, "2025-01-25"))
    refund = b.journal("sale", "OWN", refund_sequence=False)
    post("shared refund numbering", b.invoice("out_invoice", refund, "2025-01-01"))
    post("shared refund numbering 2", b.invoice("out_refund", refund, "2025-01-02"))


def scenario_currencies(b):
    sale = b.journal("sale", "FXS", restrict_mode_hash_table=True)
    for name, rate, price in (("EUR", 0.9, 10.55), ("JPY", 150.0, 1001), ("KWD", 0.3, 1.2345)):
        cur = b.env["res.currency"].with_context(active_test=False).search([("name", "=", name)])
        cur.active = True
        b.env["res.currency.rate"].create({"currency_id": cur.id, "name": "2025-01-01", "rate": rate, "company_id": b.co.id})
        post(f"secured invoice in {name}", b.invoice("out_invoice", sale, "2025-01-10", [(3, price)], currency_id=cur.id))
        post(f"secured refund in {name}", b.invoice("out_refund", sale, "2025-01-10", [(1, price)], currency_id=cur.id))


def scenario_refusals(b):
    general, sale, buy = (b.journal(k) for k in ("general", "sale", "purchase"))
    empty = b.entry(general, "2025-01-15", lines=[])
    post("empty", empty)
    twice = b.entry(general, "2025-01-15")
    post("first", twice)
    post("twice", twice)
    post("negative total", b.invoice("out_invoice", sale, "2025-01-15", [(1, 5), (1, -20)]))
    post("no customer", b.invoice("out_invoice", sale, "2025-01-15", partner_id=False))
    post("no vendor", b.invoice("in_invoice", buy, "2025-01-15", partner_id=False))
    post("no bill date", b.invoice("in_invoice", buy, False, date="2025-01-15"))
    closed = b.journal("general", "OLD")
    archived = b.entry(closed, "2025-01-15")
    post("archived journal", archived)
    account = b.account("asset_current", name="Old", code="190190")
    on_old = b.entry(general, "2025-01-16", lines=[
        Command.create({"account_id": account.id, "name": "x", "debit": 1, "credit": 0}),
        Command.create({"account_id": b.account("income").id, "name": "y", "debit": 0, "credit": 1})])
    post("archived account", on_old)
    chf = b.env["res.currency"].with_context(active_test=False).search([("name", "=", "CHF")])
    chf.active = True
    in_chf = b.invoice("out_invoice", sale, "2025-01-15", currency_id=chf.id)
    post("inactive currency", in_chf)
    post("one bad draft in a batch", b.entry(general, "2025-01-17"), empty)
    post("after the refusals", b.entry(general, "2025-01-18"))
    secured = b.journal("general", "GAP", restrict_mode_hash_table=True)
    post("secured 1", b.entry(secured, "2025-01-01"))
    post("secured gap", b.entry(secured, "2025-01-02", name="GAP/2025/01/0005"))
    post("secured 2", b.entry(secured, "2025-01-03"))

    def late():
        # Odoo's forms refuse this while drafts exist; the guards of `_post`
        # are for databases that got there another way.
        env.flush_all()
        for table, record in (("account_journal", closed), ("account_account", account), ("res_currency", chf)):
            env.cr.execute(f"UPDATE {table} SET active = FALSE WHERE id = %s", [record.id])
    return late


def scenario_locks(b, tag, posted_first, **locks):
    general, sale, buy = (b.journal(k) for k in ("general", "sale", "purchase"))
    if posted_first:
        # Numbers exist already: their shape decides the shifted date.
        for m in (b.entry(general, "2025-05-05"), b.invoice("out_invoice", sale, "2025-05-05"), b.invoice("in_invoice", buy, "2025-05-05", ref="L0")):
            m.action_post()
    drafts = [
        ("misc", b.entry(general, "2025-01-15")), ("misc open", b.entry(general, "2025-08-15")),
        ("misc today", b.entry(general, "2026-12-20")),
        ("on the last locked day", b.entry(general, "2025-03-31")), ("on the first open day", b.entry(general, "2025-04-01")),
        ("invoice", b.invoice("out_invoice", sale, "2025-01-15")), ("invoice without tax", b.invoice("out_invoice", sale, "2025-01-16", tax=False)),
        ("bill", b.invoice("in_invoice", buy, "2025-01-15", ref="L1")), ("bill without tax", b.invoice("in_invoice", buy, "2025-01-16", tax=False, ref="L2")),
        ("named", b.entry(general, "2025-01-17", name=f"{general.code}/2025/01/0009")),
    ]
    if posted_first and "fiscalyear_lock_date" in locks:
        # The draft has the name of a posted move and loses it by the shift.
        taken = b.journal("general", "TKN")
        b.entry(taken, "2025-01-17", name="TKN/2025/01/0001").action_post()
        drafts.append(("name of a posted move", b.entry(taken, "2025-01-18", name="TKN/2025/01/0001")))
    for label, m in drafts:
        post(f"{tag}: {label}", m)
    env.flush_all()

    def lock():  # in SQL: the form refuses to lock a period with drafts in it
        for field, value in locks.items():
            env.cr.execute(f"UPDATE res_company SET {field} = %s WHERE id = %s", [value, b.co.id])
    return lock


def scenario_unsupported(b):
    general, sale = b.journal("general"), b.journal("sale")
    post("unsupported: recurring", b.entry(general, "2025-01-15", auto_post="monthly"))
    original = b.entry(general, "2025-01-15")
    original.action_post()
    post("unsupported: draft reversal of a posted move", original._reverse_moves([{"date": "2025-01-20"}]))
    post("unsupported: zero invoice", b.invoice("out_invoice", sale, "2025-01-15", [(1, 0)]))
    for sign in (1, -1):
        exp, rec = b.account("income"), b.account("asset_receivable")
        amounts = (5, 0) if sign > 0 else (0, 5)
        post("unsupported: marked for reconciliation", b.entry(general, "2025-01-15", lines=[
            Command.create({"account_id": rec.id, "name": "r", "debit": amounts[0], "credit": amounts[1], "matching_number": "I7", "partner_id": b.partner.id}),
            Command.create({"account_id": exp.id, "name": "i", "debit": amounts[1], "credit": amounts[0]})]))
    digits = b.journal("general", "DIG")
    post("unsupported: digits outside ASCII", b.entry(digits, "2025-01-15", name="DIG/2025/٠٠٠٧"))
    long = b.journal("general", "LNG")
    post("unsupported: a number of ten digits", b.entry(long, "2025-01-15", name="LNG/2025/2147483648"))
    post("unsupported: invoice without a date", b.invoice("out_invoice", sale, False))


late = []
scenario_plain(Books(env.company), "calendar")
scenario_plain(Books(company("Staggered", fiscalyear_last_month="3", fiscalyear_last_day=31)), "march")
scenario_plain(Books(company("Mid-month", fiscalyear_last_month="1", fiscalyear_last_day=15)), "mid-january")
scenario_references(Books(company("References")))
scenario_names(Books(company("Names")))
scenario_currencies(Books(company("Currencies")))
late.append(scenario_refusals(Books(company("Refusals"))))
late.append(scenario_locks(Books(company("Fiscal lock")), "fiscal lock", False, fiscalyear_lock_date="2025-03-31"))
late.append(scenario_locks(Books(company("Fiscal lock 2")), "fiscal lock, numbered", True, fiscalyear_lock_date="2025-03-31"))
late.append(scenario_locks(Books(company("Tax lock")), "tax lock", True, tax_lock_date="2025-06-30", sale_lock_date="2025-02-10"))
late.append(scenario_locks(Books(company("Hard lock")), "purchase and hard lock", True, purchase_lock_date="2025-07-15", hard_lock_date="2025-02-10"))
late.append(scenario_locks(Books(company("Recent lock")), "recent lock", True, fiscalyear_lock_date="2026-11-30"))
scenario_unsupported(Books(company("Unsupported")))
if env["ir.module.module"].search([("name", "=", "l10n_de"), ("state", "=", "installed")]):
    de = Books(company("Deutsche GmbH", "base.de"))
    scenario_plain(de, "l10n_de")
env.flush_all()
for change in late:
    change()
env.cr.commit()
print("PLAN " + json.dumps(plan))
