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
# Invoices od-edit must leave alone, by what refused.tsv calls them.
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
env["res.lang"]._activate_lang("fr_FR")
position = env["account.fiscal.position"].create({"name": "Elsewhere", "company_id": company.id})
env["account.move"].create({"move_type": "entry", "date": datetime.date(2024, 5, 1), "journal_id": env["account.journal"].create({"name": "Misc", "code": "OMIS", "type": "general", "company_id": company.id}).id})
another(fiscal_position_id=position.id)
branch = {
    "to a partner who reads another language than English": another(partner_id=env["res.partner"].create({"name": "Un client", "lang": "fr_FR"}).id),
}
for what, move in branch.items():
    print("LEAVE", json.dumps([what, move.id]))

# What invoice_moves.py calls by name, for the process that edits.
known = {
    "company": company, "partner": partner, "product": product, "cash": cash, "terms": terms, "analytic": analytic, "income": income, "expense": expense,
}
print("SEEDED", json.dumps({"leave": [posted.id] + [m.id for m in branch.values()], "known": {n: [r._name, r.ids] for n, r in known.items()}, "pool": [t.id for t in pool], "currencies": [c.id for c in currencies], "partners": [p.id for p in partners], "products": [p.id for p in products]}))
env.cr.commit()
