# Creates and commits random draft invoices for edit_odoo.py to change.
#
# Run through `odoo-bin shell` on a database with `account` installed.
# EDIT_SEED and EDIT_CASES are the seed and how many. With EDIT_DUE, most taxes
# are due on payment; with EDIT_POSITIONS, there are fiscal positions that give
# other taxes and accounts; with EDIT_LANGUAGES, partners read others than English.
# With EDIT_BANK, bank transactions and statements are entered too.
# With EDIT_BUTTONS, the buttons of the form are pressed at the end.
# With EDIT_QUICK, the company checks the total that a user expects of an invoice.
# EDIT_READS is the language of the user who acts, with EDIT_LANGUAGES.
# EDIT_USER is the groups of a user who acts in the place of the superuser, by
# their XML ids with commas between. The user is of every company here.
# EDIT_BRANCHES gives the company a branch and says who acts: `branch` or `mother`.
import json
import os
import random

from odoo.exceptions import UserError, ValidationError

rng = random.Random(int(os.environ["EDIT_SEED"]))
exec(open(os.path.join(os.environ["ORACLE"], "invoice_pool.py")).read())
company.write(settings())

# ── more kinds of partners and products than the recorder has ───────────────

Partner = env["res.partner"].with_company(company)
bank = env["res.bank"].create({"name": "Bank"})


def account_at(owner, number, **vals):
    return env["res.partner.bank"].create({"partner_id": owner.id, "acc_number": number, "bank_id": bank.id, **vals})


account_at(company.partner_id, "COMPANY-1", company_id=company.id)
money = env["account.journal"].create({"name": "Bank", "code": "OBNK", "type": "bank", "company_id": company.id, "bank_account_id": account_at(company.partner_id, "COMPANY-2", company_id=company.id, currency_id=usd.id).id})
firm = Partner.create({"name": "A firm", "is_company": True, "property_payment_term_id": terms[1].id, "property_supplier_payment_term_id": terms[2].id})
contact = Partner.create({"name": "A contact", "parent_id": firm.id})
Partner.create({"name": "Goods in", "type": "delivery", "parent_id": firm.id})
account_at(firm, "FIRM-1", currency_id=usd.id, allow_out_payment=True)
account_at(firm, "FIRM-2")
account_at(firm, "FIRM-3", active=False, currency_id=eur.id)
methodical = Partner.create({"name": "Pays by method", "property_inbound_payment_method_line_id": money.inbound_payment_method_line_ids[:1].id, "property_outbound_payment_method_line_id": money.outbound_payment_method_line_ids[:1].id, "user_id": env.ref("base.user_admin").id})
for kind, code, active in [("income", "OLD1", False), ("off_balance", "OFF1", True)]:
    env["account.account"].create({"name": code, "code": code, "account_type": kind, "active": active, "company_ids": [Command.set(company.ids)]})
partners += [firm, contact, methodical]
plain_product = env["product.product"].create({"name": "Coded", "default_code": "C-1", "description_sale": "As sold", "description_purchase": "As bought"})
products += [plain_product]
if os.environ.get("EDIT_DUE"):
    waiting = account("451090", "liability_current", reconcile=True)
    late = {"tax_exigibility": "on_payment"}
    pool += [t for t in pool if t.tax_exigibility == "on_payment"] * 12 + [
        tax("on payment 9%", 9, sequence=30, cash_basis_transition_account_id=waiting.id, **late),
        tax("on payment 19%", 19, sequence=32, parts=split, cash_basis_transition_account_id=transition.id, **late),
        tax("on payment 6%", 6, sequence=33, include_base_amount=True, cash_basis_transition_account_id=transition.id, **late, **incl),
    ] * 6
    company.write({
        "tax_cash_basis_journal_id": rng.random() < 0.9 and env["account.journal"].create({"name": "Due", "code": "ODUE", "type": "general", "company_id": company.id}).id,
        "account_cash_basis_base_account_id": rng.random() < 0.5 and account("451091", "liability_current").id,
    })
if os.environ.get("EDIT_POSITIONS"):
    Position = env["account.fiscal.position"].with_company(company)
    abroad, away = account("700200", "income"), account("600200", "expense")
    be, nl, fr = (env.ref(f"base.{code}") for code in ("be", "nl", "fr"))
    owed = account("400200", "asset_receivable", reconcile=True)
    maps = [{"account_src_id": income.id, "account_dest_id": abroad.id}, {"account_src_id": expense.id, "account_dest_id": away.id}]
    positions = [
        Position.create({"name": name, "company_id": company.id, "sequence": at, "account_ids": [Command.create(m) for m in accounts], **vals})
        for at, (name, accounts, vals) in enumerate([
            ("At home", [], {"auto_apply": True, "country_id": be.id}),
            ("With a number", maps, {"auto_apply": True, "country_id": nl.id, "vat_required": True}),
            ("Near", maps[:1], {"auto_apply": True, "country_id": nl.id, "zip_from": "1000", "zip_to": "2999"}),
            ("Europe", [*maps, {"account_src_id": receivable.id, "account_dest_id": owed.id}], {"auto_apply": True, "country_group_id": env.ref("base.europe").id}),
            ("By hand", maps[1:], {}),
        ])
    ]
    home, number, near, europe, by_hand = positions
    replaced = [t for t in pool if t.name in ("21%", "6%", "21% incl")]
    for name, amount, at, of in [("0% number", 0, [number, europe], replaced[:2]), ("9% near", 9, [near], replaced[:1]), ("19% near", 19, [near], replaced[:1]), ("0% by hand", 0, [by_hand], replaced)]:
        pool.append(tax(name, amount, sequence=50 + amount, fiscal_position_ids=[Command.set([p.id for p in at])], original_tax_ids=[Command.set([t.id for t in of])]))
    partners += [
        Partner.create({"name": name, "country_id": country.id, **vals})
        for name, country, vals in [("Numbered", nl, {"vat": "NL123456782B90"}), ("Near", nl, {"zip": "1500"}), ("Far", nl, {"zip": "9000"}), ("French", fr, {}), ("Home", be, {}), ("Fixed", fr, {"property_account_position_id": by_hand.id})]
    ]
    products += [
        env["product.product"].create({"name": f"Taxed {t.name}", "taxes_id": [Command.set(t.ids)], "supplier_taxes_id": [Command.set(t.ids)], "property_account_income_id": income.id, "property_account_expense_id": expense.id, "list_price": 12.34, "standard_price": 5.6})
        for t in replaced
    ]
if os.environ.get("EDIT_BANK"):
    # What a bank says waits on an account until it is matched. The till has none.
    for at, journal in enumerate(env["account.journal"].search([("company_id", "=", company.id), ("type", "=", "bank")], order="id")):
        journal.suspense_account_id = account(f"49910{at}", "asset_current", reconcile=at % 2 == 1)
    dollars = env["account.journal"].create({"name": "Dollars", "code": "OUSD", "type": "bank", "company_id": company.id, "currency_id": usd.id})
    dollars.suspense_account_id = account("499109", "asset_current")
if os.environ.get("EDIT_QUICK"):
    company.quick_edit_mode = rng.choice(["out_invoices", "in_invoices", "out_and_in_invoices", "out_and_in_invoices"])
if os.environ.get("EDIT_LANGUAGES"):
    for code in ("fr_FR", "nl_NL"):
        env["res.lang"]._activate_lang(code)
    in_french, in_dutch = (dict(lang=code) for code in ("fr_FR", "nl_NL"))
    if os.environ.get("EDIT_READS"):
        env.user.lang = os.environ["EDIT_READS"]
    for product in products[1:]:
        # Not each has each text in each language.
        product.with_context(**in_french).name = f"{product.name} (fr)"
        if rng.random() < 0.6:
            product.write({"description_sale": "Sold", "description_purchase": "Bought"})
            product.with_context(**in_french).description_sale = "Vendu"
        if rng.random() < 0.6:
            product.with_context(**in_dutch).write({"name": "Een product", "description_purchase": "Gekocht"})
    for record in [*pool, *terms, *cash]:
        if rng.random() < 0.5:
            record.with_context(**in_french).name = f"{record.name} (fr)"
    partners += [Partner.create({"name": name, "lang": lang}) for name, lang in [("Un client", "fr_FR"), ("Een klant", "nl_NL"), ("Sans langue", False)]]
    partners[1].lang = "fr_FR"
    products += products[1:]
acting = company
if os.environ.get("EDIT_BRANCHES"):
    branch = env["res.company"].create({"name": "Branch", "parent_id": company.id, "country_id": company.country_id.id})
    env.cr.precommit.clear()
    acting, other = (branch, company) if os.environ["EDIT_BRANCHES"] == "branch" else (company, branch)
    # Some of its own, and the rest is its mother's.
    booked = {"sale": {"default_account_id": income.id}, "purchase": {"default_account_id": expense.id, "non_deductible_account_id": private.id}}
    for kind, code in [("sale", "BSAL"), ("bank", "BBNK"), ("purchase", "BPUR"), ("general", "BMIS")]:
        if rng.random() < 0.5:
            env["account.journal"].with_company(branch).create({"name": code, "code": code, "type": kind, "company_id": branch.id, **booked.get(kind, {})})
    branch.write(settings())
    if os.environ.get("EDIT_QUICK"):
        branch.quick_edit_mode = company.quick_edit_mode
    # As a chart of accounts is loaded for a branch.
    for name, of in [("property_account_receivable_id", receivable), ("property_account_payable_id", payable)]:
        env["ir.default"].set("res.partner", name, of.id, company_id=branch.id)
    cash[0].with_company(branch).write({"profit_account_id": income.id, "loss_account_id": income.id})
    env = env(context=dict(env.context, allowed_company_ids=acting.ids))
env.flush_all()
made = 0
while made < int(os.environ["EDIT_CASES"]):
    try:
        with env.cr.savepoint():
            env["account.move"].create(move_vals())
            env.flush_all()
        made += 1
    except (UserError, ValidationError, ZeroDivisionError):
        continue
# Numbers that an import or an older version left without a value. They read as
# zero, and are not the same as one when they are written.
for table, columns in {
    "account_move_line": ["discount", "sequence", "price_total", "amount_residual", "tax_base_amount"],
    "account_move": ["amount_residual", "amount_tax_signed", "invoice_currency_rate", "always_tax_exigible"],
}.items():
    env.cr.execute(f"SELECT id FROM {table} ORDER BY id")
    for (id_,) in env.cr.fetchall():
        for column in columns:
            if rng.random() < 0.15:
                env.cr.execute(f"UPDATE {table} SET {column} = NULL WHERE id = %s", [id_])
def another(vals=None, **move):
    line = {"name": "Work", "price_unit": 100, "account_id": income.id, "tax_ids": [Command.set(pool[0].ids)], **(vals or {})}
    day = datetime.date(2024, 5, 1)
    return env["account.move"].create({"move_type": "out_invoice", "partner_id": partner.id, "invoice_date": day, "date": day, "invoice_line_ids": [Command.create(line)], **move})


if rng.random() < 0.8:
    gains, losses = [env["account.account"].create({"name": name, "code": code, "account_type": kind, "company_ids": [Command.set(company.ids)]}) for name, code, kind in [("Gains", "GAIN", "income"), ("Losses", "LOSS", "expense")]]
    company.write({"currency_exchange_journal_id": env["account.journal"].create({"name": "Exchange", "code": "OEXC", "type": "general", "company_id": company.id}).id, "income_currency_exchange_account_id": gains.id, "expense_currency_exchange_account_id": losses.id})
# Where a payment is until the bank has it: by the names that a chart of accounts
# gives them, or the account of transfers. Rarely there is neither.
def liquid(name, code):
    return env["account.account"].create({"name": name, "code": code, "account_type": "asset_current", "reconcile": True, "company_ids": [Command.set(company.ids)]})


if rng.random() < 0.8:
    for name, code, what in [("Outstanding Receipts", "OUTR", "debit"), ("Outstanding Payments", "OUTP", "credit")]:
        env["ir.model.data"].create({"module": "account", "name": f"{company.id}_account_journal_payment_{what}_account_id", "model": "account.account", "res_id": liquid(name, code).id, "noupdate": True})
if rng.random() < 0.8:
    company.transfer_account_id = liquid("Transfers", "TRAN")
till = env["account.journal"].create({"name": "Till", "code": "OCSH", "type": "cash", "company_id": company.id})
if rng.random() < 0.5:
    # Paid at once, or by an account of its own.
    till.inbound_payment_method_line_ids[:1].payment_account_id = till.default_account_id
    money.outbound_payment_method_line_ids[:1].payment_account_id = liquid("Cheques", "CHEQ")
if os.environ.get("EDIT_BUTTONS"):
    # Only of what waits on such an account the window of a payment asks what becomes
    # of a difference.
    for line in (*money.inbound_payment_method_line_ids[:1], *money.outbound_payment_method_line_ids[:1]):
        line.payment_account_id = line.payment_account_id or liquid("Under way", f"WAY{line.id}")
# Invoices of a period that closes, and two journals more to change to.
closing = env["account.move"].union(*[another(invoice_date=datetime.date(2024, month, 10), date=datetime.date(2024, month, 10)) for month in (1, 1, 1, 3, 4)])
closing.action_post()
for kind, code in [("sale", "OSA2"), ("purchase", "OPU2")]:
    env["account.journal"].create({"name": code, "code": code, "type": kind, "company_id": company.id})
# What comes before these days is closed: a bill's accounting date moves on.
company.write(rng.choice([{}, {"purchase_lock_date": "2024-03-31"}, {"fiscalyear_lock_date": "2024-02-29", "tax_lock_date": "2024-04-15"}]))
posted, reset, numbered = another(), another(), another(name="INV/2024/05/0100")
for number in range(101, 105):
    another(name=f"INV/2024/05/0{number}")
# First of their months, so that another journal may take them.
for number, month in [(1, 6), (2, 6), (3, 6), (1, 7), (1, 8), (1, 9), (3, 9), (1, 10), (3, 10)]:
    another(name=f"INV/2024/{month:02}/000{number}", invoice_date=datetime.date(2024, month, 1), date=datetime.date(2024, month, 1))
(posted | reset).action_post()
reset.button_draft()
if os.environ.get("EDIT_BRANCHES"):
    for name in ("currency_exchange_journal_id", "income_currency_exchange_account_id", "expense_currency_exchange_account_id", "transfer_account_id", "tax_cash_basis_journal_id", "account_cash_basis_base_account_id"):
        if rng.random() < 0.7:
            branch[name] = company[name]
    branch.write(rng.choice([{}, {"purchase_lock_date": "2024-04-30"}, {"sale_lock_date": "2024-03-31"}]))
    # What the other one has, posted and not.
    mine, env = env, env(context=dict(env.context, allowed_company_ids=other.ids))
    env["account.move"].union(*[another(invoice_date=datetime.date(2024, month, 10), date=datetime.date(2024, month, 10)) for month in (5, 5, 6)]).action_post()
    another(invoice_date=False)
    env = mine
position = env["account.fiscal.position"].create({"name": "Elsewhere", "company_id": company.id})
env["account.move"].create({"move_type": "entry", "date": datetime.date(2024, 5, 1), "journal_id": env["account.journal"].create({"name": "Misc", "code": "OMIS", "type": "general", "company_id": company.id}).id})
another(fiscal_position_id=position.id)

if os.environ.get("EDIT_BUTTONS"):
    # What only the button checks: such a line of a bill needs all of its analytic
    # distribution.
    env["account.analytic.applicability"].create({"analytic_plan_id": analytic[0].plan_id.id, "business_domain": "bill", "applicability": "mandatory", "account_prefix": expense[:1].code, "company_id": company.id})

# What invoice_moves.py calls by name, for the process that edits.
known = {
    "company": acting, "partner": partner, "product": product, "cash": cash, "terms": terms, "analytic": analytic, "income": income, "expense": expense,
}
if os.environ.get("EDIT_BUTTONS"):
    # Whose bills are all alike.
    known["vendor"] = env["res.partner"].create({"name": "Landlord"})
user = None
if os.environ.get("EDIT_USER"):
    groups = [env.ref(xml_id).id for xml_id in ["base.group_user", *os.environ["EDIT_USER"].split(",")]]
    companies = (acting | acting.search([("id", "child_of", acting.root_id.ids)]) | acting.root_id).ids
    user = env["res.users"].create({"name": "Acts", "login": "acts", "lang": env.user.lang, "tz": env.user.tz, "company_id": acting.id, "company_ids": [(6, 0, companies)], "group_ids": [(6, 0, groups)]}).id
    env.cr.commit()
print("SEEDED", json.dumps({"user": user, "leave": [posted.id], "known": {n: [r._name, r.ids] for n, r in known.items()}, "pool": [t.id for t in pool], "currencies": [c.id for c in currencies], "partners": [p.id for p in partners], "products": [p.id for p in products], "positions": [p.id for p in positions]}))
env.cr.commit()
