# Fills in the form of moves, or with FORM_MODEL that of payments, contacts or products, new ones and some that are there, with Odoo's own stand-in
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

# What a server says of a number of the Peppol network is made up, as `od-edit --peppol-answers`
# does it. Its formats are asked for by the same names.
if os.environ.get("FORM_PEPPOL"):
    import requests
    from urllib.parse import parse_qs, urlsplit

    def answer(url, timeout=None):
        asked = {name: value[0] for name, value in parse_qs(urlsplit(url).query).items()}
        number, formats = asked["peppol_identifier"], asked["formats"].split(",")
        found = lambda of: (200, json.dumps({"result": {"identifier": number, "services": [{"href": "", "document_id": "", "formats": of}]}}))
        which = sum(number.encode()) % 5
        if which == 4:
            raise requests.exceptions.ConnectionError("no answer")
        response = requests.Response()
        response.status_code, text = [found(formats), found(formats[:1]), (200, '{"error": {"code": "NOT_FOUND"}}'), (502, "<html>")][which]
        response._content = text.encode()
        return response

    requests.get = answer
# No mail leaves, as with od-edit: it stays in the queue.
type(env["mail.mail"]).send_after_commit = lambda self: None


def web_save(self, vals, specification, next_id=None, read=type(env["base"]).web_read):
    """ Odoo's client has the form read again before the transaction ends, and od-edit reads
    nothing. What is read computes, so it is computed in another order: a bank account that
    nobody changed can then be one that this user changed. Here all is written first. """
    saved = self
    if self:
        self.write(vals)
    else:
        saved = self.create(vals)
    saved.env.flush_all()
    return read(saved.with_context(bin_size=True), specification)


for model in env.registry.values():
    model.web_save = web_save


def at_the_end(self, clear=type(env).clear):
    """ `Form` empties the cache when it has saved, before what Odoo does at the end of the
    transaction. A request of its client does not: what was changed is then noted with the
    values that are still there. An amount that is computed would be computed again, and
    rounded with the currency that the record has got. """
    if self.cr.precommit:
        self.cr.flush()
    clear(self)


type(env).clear = at_the_end


def without_nothing(self, values=Form._get_save_values):
    """ A line where only what nobody saves has changed is not sent by Odoo's client
    (`_getCommands`), and `Form` sends it with nothing. """
    return {
        name: [c for c in value if c[0] != 1 or c[2]] if isinstance(value, list) and value and isinstance(value[0], (list, tuple)) else value
        for name, value in values(self).items()
    }


Form._get_save_values = without_nothing
rng = random.Random(int(os.environ["FORM_SEED"]))
user = int(os.environ["FORM_USER"])
if user != 1:
    env = env(user=user)
    env = env(context=dict(env["res.users"].context_get()))
# As for a request: Odoo does in the name of this user what it takes back from `sudo()`.
env.transaction.default_env = env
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


def alone(record):
    """ The client names one record. What was searched with it Odoo would compute with it. """
    return record.browse(record.ids)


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
    return Form(alone(move).with_context(allowed_company_ids=company.ids, default_move_type=kind), view="account.view_move_form")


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
        form = Form(alone(payment).with_context(allowed_company_ids=company.ids, **context), view="account.view_account_payment_form")
        paid(form, company, steps)
        env.cr.flush()
        env.invalidate_all()
        return form.save().id

    on = {"model": "account.payment", "context": context, "company": company.id, **({"id": payment.id} if payment else {})}
    return attempt(act, ["form", on, steps], not payment)


NAMES = ["Anna Müller", "ACME & Söhne <GmbH>", "Zoë", "B"]
# What the lists of the menu give the form of a new one.
RANKS = [{"default_is_company": True, "default_customer_rank": 1}, {"default_is_company": True, "default_supplier_rank": 1}, {}]
# Of several countries, with their letters and without, and some that are none.
NUMBERS = ["BE0477472701", "0477472701", "BE0477472702", "DE123456788", "123456788", "12/345/67890", "FR23334175221", "23334175221", "ATU12345675", "CHE-123.456.788 TVA", "NL123456782B90", "GB123456782", "XI123456782", "EL123456783", "IT12345670017", "ESA12345674", "LU12345613", "HU12345676", "RO1234567897", "EU528003646", "12AAAAA1234AAZA", "be 0477.472.701", "/", "1", "x", "abc 123", "PL1234567883", "SE123456789701", "T7000012050002", "213123432-1"]
TELEPHONES = ["+32 2 555 12 34", "02 555 12 34", "0032 2 555 12 34", "030 123456", "+49 30 123456", "0171/1234567", "044 668 18 00", "123", "abc", "+1 212-555-0123", "06 12 34 56 78"]


def contacted(form, company, steps):
    """ Some fields of a contact and of those below it, one after the other. """
    of_company = ["|", ("company_id", "=", False), ("company_id", "parent_of", company.ids)]
    relations = {
        "parent_id": ("res.partner", [("is_company", "=", True), *of_company]),
        "country_id": ("res.country", [("code", "in", ("BE", "DE", "FR", "US", "CH", "NL", "AT", "GR", "GB", "IN"))]),
        "user_id": ("res.users", [("share", "=", False)]),
        "property_payment_term_id": ("account.payment.term", of_company),
        "property_supplier_payment_term_id": ("account.payment.term", of_company),
        "property_inbound_payment_method_line_id": ("account.payment.method.line", [("journal_id.active", "=", True), ("payment_type", "=", "inbound"), ("company_id", "parent_of", company.ids)]),
        "property_outbound_payment_method_line_id": ("account.payment.method.line", [("journal_id.active", "=", True), ("payment_type", "=", "outbound"), ("company_id", "parent_of", company.ids)]),
        "property_product_pricelist": ("product.pricelist", [("company_id", "in", (company.id, False))]),
        "property_account_position_id": ("account.fiscal.position", of_company),
        "property_account_receivable_id": ("account.account", [("company_ids", "parent_of", company.ids), ("account_type", "=", "asset_receivable")]),
        "property_account_payable_id": ("account.account", [("company_ids", "parent_of", company.ids), ("account_type", "=", "liability_payable")]),
        "company_id": ("res.company", [("id", "=", company.id)]),
        "industry_id": ("res.partner.industry", []),
        "invoice_template_pdf_report_id": ("ir.actions.report", [("id", "in", "available_invoice_template_pdf_report_ids" in form._view["fields"] and form.available_invoice_template_pdf_report_ids.ids or [])]),
    }
    own = {
        "name": lambda: rng.choice(NAMES),
        "email": lambda: rng.choice(["a@example.com", '"Anna" <anna@example.com>', "no address", "a@example.com, b@example.com", False]),
        "phone": lambda: rng.choice([*TELEPHONES, False]),
        "street": lambda: rng.choice(["Rue du Marché 1", "Hauptstraße 5", False]),
        "street2": lambda: rng.choice(["Box 3", False]),
        "zip": lambda: rng.choice(["1000", "10115", "94105", False]),
        "city": lambda: rng.choice(["Bruxelles", "Berlin", False]),
        "function": lambda: rng.choice(["Head", False]),
        "comment": lambda: rng.choice(["Closed on <Mondays>", "one\ntwo & three", ""]),
        "global_location_number": lambda: rng.choice(["5412345000013", False]),
    }
    values = {
        **own,
        "company_type": lambda: rng.choice(["person", "company"]),
        "company_name": lambda: rng.choice(["Another", False]),
        "vat": lambda: rng.choice([*NUMBERS, False]),
        "website": lambda: rng.choice(["www.example.com", "https://example.com/a?b=c#d", "example.com:80/x", "//x/y", "mailto:a", False]),
        "ref": lambda: rng.choice(["K-1", False]),
        "company_registry": lambda: rng.choice(["0477472701", "HRB 1", False]),
        "lang": lambda: rng.choice(env["res.lang"].search([]).mapped("code")),
        "autopost_bills": lambda: rng.choice(["always", "ask", "never"]),
        "peppol_eas": lambda: rng.choice(["0208", "9930", "9925", "0088"]),
        "peppol_endpoint": lambda: rng.choice(["0477472701", "DE123456788", "BE0477472701", "x y", False]),
        "use_partner_credit_limit": lambda: rng.random() < 0.5,
        "credit_limit": lambda: rng.choice([0.0, 1000.0, 12.345]),
        "vies_valid": lambda: rng.random() < 0.5,
    }
    often = ["vat", "vat", "country_id", "country_id", "phone", "company_type", "parent_id", "name"]

    def choose(of, names, where):
        """ A field that somebody can change, its value and what this stand-in takes. """
        for _ in range(20):
            name = rng.choice(names)
            # It stands twice in the form, and the client asks the one that is seen.
            if not may(of, name) or name == "company_id" and of is form and form.parent_id:
                continue
            if name == "state_id":
                found = one_of("res.country.state", [("country_id", "=?", of.country_id.id)], company, 200)
            elif name in relations:
                found = one_of(*relations[name], company)
            else:
                value = values[name]()
                return name, value, as_html(value) if name == "comment" else value
            if not of._get_modifier(name, "required") and rng.random() < 0.25:
                return name, False, env[of._record._fields[name].comodel_name]
            if found:
                return name, found.id, found
        return None

    def change(line, at):
        found = choose(line, ["name", "name", "type", "type", *own, "country_id", "state_id"], at)
        if found:
            name, value, given = found
            steps.append({"line": ["child_ids", at, name, value]})
            setattr(line, name, given)

    values["type"] = lambda: rng.choice(["contact", "invoice", "delivery", "other"])
    lines = may(form, "child_ids")
    for _ in range(rng.choice([2, 4, 6, 9])):
        what, rows = rng.random(), form._values["child_ids"] if lines else []
        if not lines or what < 0.7:
            if may(form, "category_id") and rng.random() < 0.1:
                some = list(env["res.partner.category"].search([], limit=12))
                some = rng.sample(some, min(len(some), rng.choice([0, 1, 2])))
                steps.append({"set": ["category_id", [tag.id for tag in some]]})
                form.category_id.set(env["res.partner.category"].union(*some))
            elif found := choose(form, [*often, *relations, "state_id", *(name for name in values if name != "type")], None):
                name, value, given = found
                steps.append({"set": [name, value]})
                setattr(form, name, given)
        elif what < 0.82 or not rows:
            steps.append({"add": ["child_ids", None]})
            at = len(rows)
            with form.child_ids.new() as line:
                # One without a name is for the client to refuse.
                steps.append({"line": ["child_ids", at, "name", "Child"]})
                line.name = "Child"
                change(line, at)
        elif what < 0.95:
            at = rng.randrange(len(rows))
            with form.child_ids.edit(at) as line:
                change(line, at)
        else:
            at = rng.randrange(len(rows))
            steps.append({"drop": ["child_ids", at]})
            form.child_ids.remove(at)
    if not form.name and may(form, "name"):
        steps.append({"set": ["name", "Given last"]})
        form.name = "Given last"


def write_contact(partner, context, company):
    steps = []

    def act():
        form = Form(alone(partner).with_context(allowed_company_ids=company.ids, **context), view="base.view_partner_form")
        contacted(form, company, steps)
        env.cr.flush()
        env.invalidate_all()
        return form.save().id

    on = {"model": "res.partner", "context": context, "company": company.id, **({"id": partner.id} if partner else {})}
    return attempt(act, ["form", on, steps], not partner)


def sold(form, company, steps):
    """ Some fields of a product, its attributes and its prices, one after the other. """
    of_company = ["|", ("company_id", "=", False), ("company_id", "parent_of", company.ids)]
    accounts = [("company_ids", "parent_of", company.ids), ("account_type", "not in", ("asset_receivable", "liability_payable", "asset_cash", "liability_credit_card", "off_balance"))]
    relations = {
        "company_id": ("res.company", [("id", "in", env.user.company_ids.ids)]),
        "categ_id": ("product.category", []),
        "uom_id": ("uom.uom", []),
        "property_account_income_id": ("account.account", accounts),
        "property_account_expense_id": ("account.account", accounts),
    }
    several = {
        "taxes_id": ("account.tax", [("type_tax_use", "=", "sale"), *of_company]),
        "supplier_taxes_id": ("account.tax", [("type_tax_use", "=", "purchase"), *of_company]),
        "combo_ids": ("product.combo", of_company),
    }
    values = {
        "name": lambda: rng.choice(["Tisch", "Stuhl & <b>", "Brett\u00a0 1", "x", False]),
        "sale_ok": lambda: rng.random() < 0.5,
        "purchase_ok": lambda: rng.random() < 0.5,
        "type": lambda: rng.choice(["consu", "consu", "service", "combo"]),
        "list_price": lambda: rng.choice([0.0, 19.99, 100.0, 1234.567, -5.0]),
        "standard_price": lambda: rng.choice([0.0, 7.5, 99.994]),
        "default_code": lambda: rng.choice(["R 1", "K-1", "a & b", False]),
        "barcode": lambda: rng.choice(["4006381333931", "12345670", "x", False]),
        "description": lambda: rng.choice(["Only <us>", "one\ntwo", "", "The best of them all\ntwo", "three\nThe best of all"]),
        "weight": lambda: rng.choice([0.0, 1.5, 0.123456]),
        "volume": lambda: rng.choice([0.0, 2.25]),
    }
    of_price = {
        "compute_price": lambda: rng.choice(["fixed", "percentage", "formula"]),
        "fixed_price": lambda: rng.choice([10.0, 99.994, 0.0]),
        "percent_price": lambda: rng.choice([5.0, 12.5, 0.0]),
        "min_quantity": lambda: rng.choice([0.0, 2.0, 10.5]),
        "date_start": lambda: rng.choice(["2026-12-01 08:00:00", "2027-01-01 00:00:00", False]),
        "date_end": lambda: rng.choice(["2026-12-31 22:59:59", "2027-12-31 22:59:59", False]),
        "base": lambda: rng.choice(["list_price", "standard_price", "pricelist"]),
        "price_discount": lambda: rng.choice([10.0, -3.5]),
        "price_markup": lambda: rng.choice([20.0, 0.0]),
        "price_round": lambda: rng.choice([0.0, 0.05, 1.0]),
        "price_surcharge": lambda: rng.choice([1.0, -0.01]),
    }

    def related(of, name, model, domain):
        if not of._get_modifier(name, "required") and rng.random() < 0.25:
            return name, False, env[model]
        found = one_of(model, domain, company)
        return found and (name, found.id, found)

    def choose(names):
        for _ in range(20):
            name = rng.choice(names)
            if not may(form, name):
                continue
            if name in relations:
                found = related(form, name, *relations[name])
                if found:
                    return found
                continue
            value = values[name]()
            return name, value, as_html(value) if name == "description" else value
        return None

    def attribute(line, at):
        if not line.attribute_id or not line.id and rng.random() < 0.3:
            found = one_of("product.attribute", [], company)
            steps.append({"line": ["attribute_line_ids", at, "attribute_id", found.id]})
            line.attribute_id = found
        some = list(env["product.attribute.value"].search([("attribute_id", "=", line.attribute_id.id)]))
        some = rng.sample(some, rng.randint(0 if rng.random() < 0.1 or not some else 1, len(some)))
        steps.append({"line": ["attribute_line_ids", at, "value_ids", [one.id for one in some]]})
        line.value_ids.set(env["product.attribute.value"].union(*some))

    def price(line, at):
        for _ in range(rng.choice([1, 2, 3])):
            name = rng.choice(["compute_price", "pricelist_id", "product_id", "base_pricelist_id", *of_price])
            if not may(line, name):
                continue
            of = {
                "pricelist_id": ("product.pricelist", [("company_id", "in", (company.id, False))]),
                "base_pricelist_id": ("product.pricelist", [("company_id", "in", (company.id, False)), ("id", "!=", line.pricelist_id.id)]),
                "product_id": ("product.product", [("product_tmpl_id", "=", form.id)]),
            }.get(name)
            if of:
                found = related(line, name, *of)
            else:
                value = of_price[name]()
                found = name, value, value
            if found:
                name, value, given = found
                steps.append({"line": ["pricelist_rule_ids", at, name, value]})
                setattr(line, name, given)

    for _ in range(rng.choice([2, 4, 6, 9])):
        what = rng.random()
        of, change = ("attribute_line_ids", attribute) if what < 0.8 else ("pricelist_rule_ids", price)
        if what < 0.6 or not may(form, of):
            name = rng.choice(list(several))
            if rng.random() < 0.2 and may(form, name):
                some = list(env[several[name][0]].with_context(allowed_company_ids=company.ids).search(several[name][1], limit=12))
                some = rng.sample(some, min(len(some), rng.choice([0, 1, 2])))
                steps.append({"set": [name, [one.id for one in some]]})
                getattr(form, name).set(env[several[name][0]].union(*some))
            elif found := choose(["name", "type", "list_price", *relations, *values]):
                name, value, given = found
                steps.append({"set": [name, value]})
                setattr(form, name, given)
            continue
        lines, rows = getattr(form, of), form._values[of]
        where = rng.random()
        if where < 0.5 or not rows:
            last = max((row["sequence"] for row in rows.to_list_of_vals()), default=None) if of == "attribute_line_ids" and rows else None
            steps.append({"add": [of, None]})
            with lines.new() as line:
                if last is not None:
                    line.sequence = last + 1
                change(line, len(rows))
        elif where < 0.8:
            at = rng.randrange(len(rows))
            with lines.edit(at) as line:
                change(line, at)
        else:
            at = rng.randrange(len(rows))
            steps.append({"drop": [of, at]})
            lines.remove(at)
    if not form.name:
        steps.append({"set": ["name", "Given last"]})
        form.name = "Given last"


def write_product(product, context, company):
    steps = []

    def act():
        form = Form(alone(product).with_context(allowed_company_ids=company.ids, **context), view="product.product_template_only_form_view")
        sold(form, company, steps)
        env.cr.flush()
        env.invalidate_all()
        return form.save().id

    on = {"model": "product.template", "context": context, "company": company.id, **({"id": product.id} if product else {})}
    return attempt(act, ["form", on, steps], not product)


companies = env.user.company_ids if user != 1 else env["res.company"].sudo().search([])
companies = companies.filtered(lambda company: env["account.journal"].sudo().search_count([("company_id", "=", company.id)]))
if os.environ.get("FORM_MODEL") == "account.payment":
    there = env["account.payment"].sudo().search([("company_id", "in", companies.ids)], order="id").with_env(env)
    for _ in range(int(os.environ["FORM_CASES"])):
        company = rng.choice(list(companies))
        made = write_payment(env["account.payment"], rng.choice(CONTEXTS), company)
        for payment in [env["account.payment"].browse(made or ()), rng.choice(list(there)) if there else None]:
            if payment and rng.random() < 0.6:
                write_payment(payment, rng.choice(CONTEXTS), payment.sudo().company_id)
elif os.environ.get("FORM_MODEL") == "res.partner":
    there = env["res.partner"].sudo().search([], order="id").with_env(env)
    # One of a company that is not active is seen where it has a user, and then refuses to have
    # lines: Odoo says so when a line is opened, and od-edit when it is saved.
    there_in = lambda company: there.exists().filtered(lambda partner: not partner.sudo().company_id or partner.sudo().company_id == company)
    for _ in range(int(os.environ["FORM_CASES"])):
        company = rng.choice(list(companies))
        made = write_contact(env["res.partner"], rng.choice(RANKS), company)
        for partner in [env["res.partner"].browse(made or ()), rng.choice(list(there_in(company)))]:
            if partner and rng.random() < 0.6:
                write_contact(partner, rng.choice(RANKS), company)
elif os.environ.get("FORM_MODEL") == "product.template":
    there = env["product.template"].sudo().search([], order="id").with_env(env)
    there_in = lambda company: there.exists().filtered(lambda product: not product.sudo().company_id or product.sudo().company_id == company)
    for _ in range(int(os.environ["FORM_CASES"])):
        company = rng.choice(list(companies))
        made = write_product(env["product.template"], {}, company)
        for product in [env["product.template"].browse(made or ()).exists(), rng.choice(list(there_in(company)))]:
            if product and rng.random() < 0.6:
                write_product(product, {}, company)
else:
    there = env["account.move"].sudo().search([("company_id", "in", companies.ids)], order="id").with_env(env)
    for _ in range(int(os.environ["FORM_CASES"])):
        company = rng.choice(list(companies))
        made = write(env["account.move"], rng.choice(NEW), company)
        some = [move for move in [env["account.move"].browse(made or ()), rng.choice(list(there)) if there else None] if move]
        for move in some:
            if rng.random() < 0.6:
                write(move, move.sudo().move_type, move.sudo().company_id)
print("FILLED", dict(counts))
