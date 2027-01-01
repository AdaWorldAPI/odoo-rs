# Fills in the form of moves, or with FORM_MODEL=account.payment of payments, new ones and some that are there, with Odoo's own stand-in
# for its client, `odoo.tests.Form`, and writes them, a transaction each. Prints what was
# done as od-edit takes it, after `EDIT `, with Odoo's message as one item more where it
# refused it.
#
# Run through `odoo-bin shell`. FORM_SEED chooses what is done, FORM_CASES how often, and
# FORM_USER is the id of who does it.
import collections
import html
import json
import os
import random

import psycopg2

from odoo.exceptions import RedirectWarning, UserError, ValidationError
from odoo.tests.form import Form, O2MProxy

# No mail leaves, as with od-edit: it stays in the queue.
type(env["mail.mail"]).send_after_commit = lambda self: None


def at_the_end(self, clear=type(env).clear):
    """ `Form` empties the cache when it has saved, before what Odoo does at the end of the
    transaction. A request of its client does not: what was changed is then noted with the
    values that are still there. An amount that is computed would be computed again, and
    rounded with the currency that the record has got. """
    if self.cr.precommit:
        self.cr.flush()
    clear(self)


type(env).clear = at_the_end
rng = random.Random(int(os.environ["FORM_SEED"]))
user = int(os.environ["FORM_USER"])
if user != 1:
    env = env(user=user)
    env = env(context=dict(env["res.users"].context_get()))
counts = collections.Counter()
NEW = ["out_invoice", "out_invoice", "in_invoice", "out_refund", "in_refund", "out_receipt", "in_receipt", "entry"]
DAYS = ["2024-02-01", "2024-05-20", "2026-12-15", "2027-01-15", "2099-01-31"]
WORDS = ["Work", "Tisch & Stühle", "a <b> c", "é €", "Zwei\nZeilen", ""]


def sequences(before=None):
    """ How far every sequence is, or those that moved set back to that. """
    env.cr.execute("SELECT string_agg(format('SELECT %L, last_value, is_called FROM %I', sequencename, sequencename), ' UNION ALL ') FROM pg_sequences WHERE schemaname = current_schema")
    env.cr.execute(env.cr.fetchone()[0])
    now = {name: state for name, *state in env.cr.fetchall()}
    for name in before or ():
        if now[name] != before[name]:
            env.cr.execute("SELECT setval(%s, %s, %s)", (name, *before[name]))
    return now


class OfKind(O2MProxy):
    """ The lines of a form, where the button for a section or a note adds one. """
    @property
    def _model(self):
        model = super()._model
        return model.with_context(default_display_type=self.kind) if self.kind else model


def lines_of(form, name, kind=None):
    proxy = OfKind(form, name)
    proxy.kind = kind
    return proxy


def one_of(model, domain, company, limit=40):
    """ A record that somebody can choose. """
    found = env[model].with_context(allowed_company_ids=company.ids).search(domain, limit=limit)
    return rng.choice(list(found)) if found else None


def may(form, name):
    # The view has the journal twice, and this stand-in takes it for free where either is.
    if name == "journal_id" and form.posted_before and form.name not in (False, "", "/"):
        return False
    return name in form._view["fields"] and not form._get_modifier(name, "readonly") and not form._get_modifier(name, "invisible")


def head(form, company):
    """ A field of the move and what somebody gives it: for od-edit and for Odoo. """
    of_company = ["|", ("company_id", "=", False), ("company_id", "parent_of", company.ids)]
    purchase = form.move_type.startswith("in_")
    relations = {
        "partner_id": ("res.partner", of_company),
        "invoice_payment_term_id": ("account.payment.term", of_company),
        "currency_id": ("res.currency", []),
        "invoice_user_id": ("res.users", [("share", "=", False)]),
        "fiscal_position_id": ("account.fiscal.position", of_company),
        "journal_id": ("account.journal", [("id", "in", form.suitable_journal_ids.ids)]),
        "invoice_incoterm_id": ("account.incoterms", []),
        "invoice_cash_rounding_id": ("account.cash.rounding", []),
        "partner_bank_id": ("res.partner.bank", [("partner_id", "=", form.bank_partner_id.id)]),
        "preferred_payment_method_line_id": ("account.payment.method.line", [("payment_type", "=", "outbound" if purchase else "inbound"), ("company_id", "parent_of", company.ids)]),
        "partner_shipping_id": ("res.partner", of_company),
    }
    values = {
        "invoice_date": lambda: rng.choice([*DAYS, *([] if purchase else [False])]),
        "date": lambda: rng.choice(DAYS),
        "invoice_date_due": lambda: rng.choice(DAYS),
        "delivery_date": lambda: rng.choice([*DAYS, False]),
        "ref": lambda: rng.choice(["R-1", "A & <b>", False]),
        "payment_reference": lambda: rng.choice(["P/1", "é €", False]),
        "incoterm_location": lambda: rng.choice(["Berlin", False]),
        "checked": lambda: not form.checked,
        "narration": lambda: rng.choice(["Net 30 days", "Zahlbar\nbis morgen & <später>", ""]),
        "quick_edit_total_amount": lambda: rng.choice([0.0, 119.0, 50.5]),
        "invoice_currency_rate": lambda: rng.choice([1.5, 0.25]),
        "name": lambda: rng.choice(["OWN/2026/00001", "X/1"]),
    }
    often = ["partner_id", "partner_id", "invoice_date", "invoice_payment_term_id", "currency_id", "ref"]
    for _ in range(20):
        name = rng.choice([*often, *relations, *values])
        # A number of one's own is given seldom, and a rate only where there is one.
        if not may(form, name) or name == "name" and rng.random() < 0.8:
            continue
        if name not in relations:
            value = values[name]()
            return name, value, value
        needed = form._get_modifier(name, "required")
        if not needed and name != "partner_id" and rng.random() < 0.2:
            return name, False, env[relations[name][0]]
        record = one_of(*relations[name], company)
        if record:
            return name, record.id, record
    return None


def as_html(text):
    return "".join(f"<p>{html.escape(line, quote=False)}</p>" for line in text.split("\n")) if text else False


def of_line(form, line, company, entry):
    """ A field of a line and what somebody gives it. """
    kind = line.display_type
    shown = [name for name in line._view["fields"] if not line._get_modifier(name, "readonly") and not line._get_modifier(name, "column_invisible") and not line._get_modifier(name, "invisible")]
    if kind in ("line_section", "line_subsection", "line_note"):
        shown = ["name"]
    sale = form.move_type.startswith("out_")
    taxes = [("type_tax_use", "=?", form.invoice_filter_type_domain), ("company_id", "parent_of", company.ids), ("country_id", "=", form.tax_country_id.id)]
    accounts = [("company_ids", "parent_of", company.ids), ("account_type", "not in", ("asset_receivable", "liability_payable", "off_balance"))]
    for _ in range(20):
        name = rng.choice(["account_id", "name", "debit", "credit", "partner_id"] if entry else ["product_id", "name", "quantity", "price_unit", "price_unit", "discount", "tax_ids", "account_id", "deductible_amount"])
        if name not in shown:
            continue
        if name == "tax_ids":
            some = list(env["account.tax"].with_context(allowed_company_ids=company.ids).search(taxes, limit=12))
            some = rng.sample(some, min(len(some), rng.choice([0, 1, 1, 2])))
            return name, [tax.id for tax in some], env["account.tax"].union(*some)
        if name in ("product_id", "account_id", "partner_id"):
            model, domain = {"product_id": ("product.product", [("sale_ok" if sale else "purchase_ok", "=", True)]), "account_id": ("account.account", accounts), "partner_id": ("res.partner", [("company_id", "in", (False, company.id))])}[name]
            record = one_of(model, domain, company)
            if record:
                return name, record.id, record
            continue
        value = {"name": lambda: rng.choice(WORDS) or False, "quantity": lambda: rng.choice([0.0, 1.0, 2.5, -1.0, 3.333]), "price_unit": lambda: rng.choice([0.0, 19.99, 100.0, 1234.567]), "discount": lambda: rng.choice([0.0, 5.0, 33.33]), "deductible_amount": lambda: rng.choice([100.0, 50.0]), "debit": lambda: rng.choice([100.0, 12.34]), "credit": lambda: rng.choice([100.0, 12.34])}[name]()
        return name, value, value
    return None


def fill(form, company, steps):
    """ Some steps, one after the other. """
    entry = form.move_type == "entry"
    of = "line_ids" if entry else "invoice_line_ids"
    lines = of in form._view["fields"] and not form._get_modifier(of, "readonly") and not form._get_modifier(of, "invisible")

    def change(line, at, name, value, given):
        steps.append({"line": [of, at, name, value]})
        setattr(line, name, given) if name != "tax_ids" else line.tax_ids.set(given)

    for _ in range(rng.choice([2, 4, 6, 9])):
        what = rng.random()
        rows = form._values[of] if lines else []
        if not lines or what < 0.45:
            found = head(form, company)
            if found:
                name, value, given = found
                steps.append({"set": [name, value]})
                setattr(form, name, as_html(given) if name == "narration" else given)
        elif what < 0.65 or not rows:
            kind = None if entry else rng.choice([None, None, None, "line_section", "line_note"])
            last = max((row["sequence"] for row in rows.to_list_of_vals()), default=None) if rows else None
            steps.append({"add": [of, kind]})
            at = len(rows)
            with lines_of(form, of, kind).new() as line:
                if last is not None and not entry:
                    line.sequence = last + 1
                if entry:
                    account = one_of("account.account", [("company_ids", "parent_of", company.ids)], company)
                    change(line, at, "account_id", account.id, account)
        elif what < 0.93:
            at = rng.randrange(len(rows))
            with lines_of(form, of).edit(at) as line:
                found = of_line(form, line, company, entry)
                if found:
                    change(line, at, *found)
        else:
            at = rng.randrange(len(rows))
            steps.append({"drop": [of, at]})
            lines_of(form, of).remove(at)
    if form.move_type.startswith("in_") and not form.invoice_date:
        steps.append({"set": ["invoice_date", "2026-12-15"]})
        form.invoice_date = "2026-12-15"


def attempt(act, printed, is_new):
    """ Do it in a transaction of its own. What the client itself would not send is not
    printed. """
    before = sequences()
    env.invalidate_all()
    done = None
    try:
        done = act()
        env.flush_all()
        env.cr.commit()
        env.registry.signal_changes()
        why = []
    except (UserError, ValidationError, RedirectWarning, AssertionError, psycopg2.IntegrityError, psycopg2.ProgrammingError) as e:
        env.cr.rollback()
        env.registry.reset_changes()
        env.invalidate_all()
        # A sequence does not roll back.
        sequences(before)
        env.cr.commit()
        # Nor what the database refuses, whose words have the whole row in them.
        if isinstance(e, (AssertionError, psycopg2.IntegrityError)):
            counts["not sent" if isinstance(e, AssertionError) else "refused by the database"] += 1
            if os.environ.get("FORM_SAYS"):
                print("ASSERT", e, json.dumps(printed))
            return None
        # A mistake in Odoo itself, as for a new number of a posted move that the client has
        # not saved: od-edit does not do it either.
        if isinstance(e, psycopg2.ProgrammingError):
            counts["Odoo fails"] += 1
            print("EDIT " + json.dumps([*printed, None]))
            return None
        why = [e.args[0] if isinstance(e, RedirectWarning) else str(e)]
    print("EDIT " + json.dumps([*printed, *why]))
    counts["refused" if why else "done", "new" if is_new else "there"] += 1
    return done


def form_of(move, kind, company):
    return Form(move.with_context(allowed_company_ids=company.ids, default_move_type=kind), view="account.view_move_form")


def write(move, kind, company):
    steps = []

    def act():
        form = form_of(move, kind, company)
        fill(form, company, steps)
        # The client saves with another request, when those before have ended. Otherwise the
        # chatter writes in their context, as a partner's name with the address.
        env.cr.flush()
        env.invalidate_all()
        return form.save().id

    on = {"id": move.id, "type": kind} if move else {"company": company.id, "type": kind}
    return attempt(act, ["form", on, steps], not move)


def paid(form, company, steps):
    """ Some fields of a payment, one after the other. """
    for _ in range(rng.choice([2, 4, 6, 9])):
        bank = {"partner_bank_id": form.available_partner_bank_ids.ids, "journal_id": form.available_journal_ids.ids, "payment_method_line_id": form.available_payment_method_line_ids.ids}
        relations = {
            "partner_id": ("res.partner", ["|", ("company_id", "=", False), ("company_id", "parent_of", company.ids), "|", ("parent_id", "=", False), ("is_company", "=", True)]),
            "currency_id": ("res.currency", []),
            **{name: (env["account.payment"]._fields[name].comodel_name, [("id", "in", ids)]) for name, ids in bank.items()},
        }
        values = {
            "amount": lambda: rng.choice([0.0, 100.0, 12.34, 1234.567]),
            "date": lambda: rng.choice(DAYS),
            "memo": lambda: rng.choice(["R-1", "A & <b>", False]),
            "payment_type": lambda: rng.choice(["inbound", "outbound"]),
        }
        name = rng.choice(["partner_id", "amount", "amount", *relations, *values])
        if not may_pay(form, name):
            continue
        if name in values:
            value = given = values[name]()
        elif name in ("partner_id", "partner_bank_id") and not form._get_modifier(name, "required") and rng.random() < 0.2:
            value, given = False, env[relations[name][0]]
        elif given := one_of(*relations[name], company):
            value = given.id
        else:
            continue
        steps.append({"set": [name, value]})
        setattr(form, name, given)


def may_pay(form, name):
    # The view has it twice. One is hidden and could be changed, which this stand-in goes
    # by, and the other is there for who may see currencies, as long as it is a draft.
    if name == "currency_id" and (form.state != "draft" or not env.user.has_group("base.group_multi_currency")):
        return False
    return name in form._view["fields"] and not form._get_modifier(name, "readonly") and not form._get_modifier(name, "invisible")


# What the lists of the menu give the form of a new one.
CONTEXTS = [
    {"default_payment_type": way, "default_partner_type": of, "default_move_journal_types": ["bank", "cash"], "display_account_trust": True}
    for way, of in (("inbound", "customer"), ("outbound", "supplier"))
]


def write_payment(payment, context, company):
    steps = []

    def act():
        form = Form(payment.with_context(allowed_company_ids=company.ids, **context), view="account.view_account_payment_form")
        paid(form, company, steps)
        env.cr.flush()
        env.invalidate_all()
        return form.save().id

    on = {"model": "account.payment", "context": context, "company": company.id, **({"id": payment.id} if payment else {})}
    return attempt(act, ["form", on, steps], not payment)


companies = env.user.company_ids if user != 1 else env["res.company"].sudo().search([])
companies = companies.filtered(lambda company: env["account.journal"].sudo().search_count([("company_id", "=", company.id)]))
if os.environ.get("FORM_MODEL") == "account.payment":
    there = env["account.payment"].sudo().search([("company_id", "in", companies.ids)], order="id")
    for _ in range(int(os.environ["FORM_CASES"])):
        company = rng.choice(list(companies))
        made = write_payment(env["account.payment"], rng.choice(CONTEXTS), company)
        for payment in [env["account.payment"].browse(made or ()), rng.choice(list(there)) if there else None]:
            if payment and rng.random() < 0.6:
                write_payment(payment, rng.choice(CONTEXTS), payment.sudo().company_id)
else:
    there = env["account.move"].sudo().search([("company_id", "in", companies.ids)], order="id")
    for _ in range(int(os.environ["FORM_CASES"])):
        company = rng.choice(list(companies))
        made = write(env["account.move"], rng.choice(NEW), company)
        some = [move for move in [env["account.move"].browse(made or ()), rng.choice(list(there)) if there else None] if move]
        for move in some:
            if rng.random() < 0.6:
                write(move, move.sudo().move_type, move.sudo().company_id)
print("FILLED", dict(counts))
