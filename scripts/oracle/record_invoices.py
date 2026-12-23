# Records what Odoo makes of random invoices, for crates/od-invoice/tests.
#
# Creates each invoice through the ORM, reads every journal item and total back,
# then changes the invoice a few times and reads it again. Run like
# record_tax.py; INVOICE_OUT, INVOICE_CASES and INVOICE_SEED are the file, the
# size and the seed.
import datetime
import json
import os
import random

from odoo import fields, models
from odoo.exceptions import UserError, ValidationError
from odoo.fields import Command
from odoo.tools import frozendict

rng = random.Random(int(os.environ.get("INVOICE_SEED", "1")))
CASES = int(os.environ.get("INVOICE_CASES", "60"))

exec(open(os.path.join(os.environ["ORACLE"], "pool.py")).read())

# ── more of the company ─────────────────────────────────────────────────────

plain = enc


def enc(v):
    return {"date": v.isoformat()} if isinstance(v, datetime.date) else plain(v)


receivable, payable = account("400000", "asset_receivable", reconcile=True), account("440000", "liability_payable", reconcile=True)
expense, discounts, rebates = account("600000", "expense"), account("708000", "expense"), account("608000", "income")
private = account("499000", "asset_current")
journals = env["account.journal"].create([
    {"name": "Sales", "code": "OSAL", "type": "sale", "default_account_id": income.id, "company_id": company.id},
    {"name": "Bills", "code": "OPUR", "type": "purchase", "default_account_id": expense.id, "non_deductible_account_id": private.id, "company_id": company.id},
])
company.write({"account_discount_expense_allocation_id": False, "account_discount_income_allocation_id": False})
plan = env["account.analytic.plan"].create({"name": "Plan"})
analytic = env["account.analytic.account"].create([{"name": f"A{i}", "plan_id": plan.id, "company_id": company.id} for i in range(3)])
for i, currency in enumerate(dict.fromkeys(c for c in currencies if c != eur)):
    env["res.currency.rate"].create([
        {"name": day, "currency_id": currency.id, "company_id": company.id, "rate": rate * (i + 1)}
        for day, rate in (("2023-01-01", 1.1), ("2024-02-10", 0.0375), ("2024-06-01", 161.42))
    ])


def term(name, *parts, **vals):
    return env["account.payment.term"].create({
        "name": name, "company_id": company.id, **vals,
        "line_ids": [Command.create({"value": kind, "value_amount": amount, "nb_days": days, "delay_type": delay, **more}) for kind, amount, days, delay, more in parts],
    })


after, eom, eonm, on_the = "days_after", "days_after_end_of_month", "days_after_end_of_next_month", "days_end_of_month_on_the"
early = {"early_discount": True, "discount_percentage": 2.0, "discount_days": 7}
terms = env["account.payment.term"].union(
    term("now", ("percent", 100, 0, after, {})), term("30 days", ("percent", 100, 30, after, {})),
    term("30/70", ("percent", 30, 0, after, {}), ("percent", 70, 60, after, {})),
    term("thirds", ("percent", 33.33, 10, eom, {}), ("percent", 33.33, 5, eonm, {}), ("percent", 33.34, 45, on_the, {"days_next_month": "15"})),
    term("fixed first", ("fixed", 25, 0, after, {}), ("percent", 50, 15, on_the, {"days_next_month": "0"}), ("percent", 50, 90, after, {})),
    term("same day twice", ("percent", 50, 30, after, {}), ("percent", 50, 30, after, {})),
    term("early, included", ("percent", 100, 30, after, {}), early_pay_discount_computation="included", **early),
    term("early, excluded", ("percent", 100, 30, after, {}), early_pay_discount_computation="excluded", **early),
    term("early, mixed", ("percent", 100, 30, after, {}), early_pay_discount_computation="mixed", **early),
)
env.flush_all()

# ── the cases ───────────────────────────────────────────────────────────────

LINE_IN = "display_type name price_unit quantity discount tax_ids account_id partner_id product_id product_uom_id analytic_distribution deductible_amount sequence extra_tax_data".split()
LINE_OUT = """display_type name account_id partner_id currency_id balance amount_currency debit credit tax_base_amount tax_repartition_line_id tax_line_id
    tax_group_id group_tax_id tax_ids tax_tag_ids date_maturity discount_date discount_balance discount_amount_currency price_unit quantity discount price_subtotal
    price_total sequence amount_residual amount_residual_currency reconciled is_storno analytic_distribution currency_rate is_refund""".split()
MOVE_IN = """move_type state company_id journal_id partner_id commercial_partner_id currency_id invoice_date date invoice_payment_term_id invoice_cash_rounding_id
    fiscal_position_id payment_reference ref taxable_supply_date inalterable_hash is_storno reversed_entry_id""".split()
MOVE_OUT = """amount_untaxed amount_tax amount_total amount_residual amount_untaxed_signed amount_untaxed_in_currency_signed amount_tax_signed amount_total_signed
    amount_total_in_currency_signed amount_residual_signed invoice_date_due invoice_currency_rate direction_sign tax_totals""".split()


def price():
    return rng.choice([
        lambda: round(rng.uniform(0.01, 5), 2), lambda: round(rng.uniform(1, 2000), 2), lambda: float(rng.randint(1, 500)),
        lambda: round(rng.uniform(0.001, 50), 4), lambda: -round(rng.uniform(1, 300), 2), lambda: 0.0, lambda: round(rng.uniform(1e5, 1e7), 2),
    ])()


def line_vals(purchase):
    if rng.random() < 0.08:
        return {"display_type": rng.choice(["line_section", "line_note"]), "name": "A title"}
    vals = {
        "name": rng.choice(["Work", "Parts", "Travel"]), "price_unit": price(), "quantity": rng.choice([1.0, 1.0, 2.0, 3.0, 0.5, 1.33, 12.0, -1.0]),
        "discount": rng.choice([0.0, 0.0, 0.0, 10.0, 33.33, 100.0, 5.5]), "account_id": rng.choice([income, income, expense]).id,
        "tax_ids": [Command.set(Tax.union(*rng.sample(pool, rng.choice([0, 1, 1, 1, 2, 3]))).ids)],
    }
    if rng.random() < 0.2:
        vals["product_id"] = product.id
    if rng.random() < 0.2:
        split = rng.choice([100, 60, 25.5])
        vals["analytic_distribution"] = {str(analytic[0].id): split, str(analytic[rng.randint(1, 2)].id): 100 - split} if split < 100 else {str(analytic[0].id): 100}
    if purchase and rng.random() < 0.15:
        vals["deductible_amount"] = rng.choice([50.0, 0.0, 33.33])
    return vals


def move_vals():
    kind = rng.choice(["out_invoice", "out_invoice", "in_invoice", "in_invoice", "out_refund", "in_refund", "out_receipt", "in_receipt"])
    day = datetime.date(2024, 1, 1) + datetime.timedelta(rng.randint(0, 300))
    return {
        "move_type": kind, "partner_id": partner.id, "invoice_date": day, "date": day, "currency_id": rng.choice(currencies).id,
        "invoice_payment_term_id": rng.choice([False, *terms.ids]), "invoice_cash_rounding_id": rng.choice([False, False, False, *cash.ids]),
        "ref": rng.choice([False, "R-1"]), "payment_reference": rng.choice([False, False, "PAY 1"]),
        "invoice_line_ids": [Command.create(line_vals(kind.startswith("in_"))) for _ in range(rng.choice([1, 1, 2, 3, 5]))],
    }


def observe(move):
    env.flush_all()
    env.invalidate_all()
    lines = move.line_ids.sorted("id")
    return {"move": {n: enc(move[n]) for n in MOVE_OUT}, "lines": [{n: enc(line[n]) for n in LINE_OUT} for line in lines]}


def edit(move):
    """A change to a draft, as `write` takes it: the invoice's own values, and
    commands on its lines by their place among the invoice lines."""
    lines = move.invoice_line_ids.sorted("id")
    purchase = move.is_purchase_document(include_receipts=True)
    products = [i for i, line in enumerate(lines) if line.display_type == "product"]
    kind = rng.choice(["price", "price", "taxes", "add", "remove", "currency", "term", "date", "rounding", "discount"])
    if kind in ("price", "taxes", "discount") and products:
        vals = {"price": {"price_unit": price()}, "discount": {"discount": rng.choice([0.0, 12.5])}, "taxes": {"tax_ids": [Command.set(Tax.union(*rng.sample(pool, rng.randint(0, 2))).ids)]}}[kind]
        return {}, [["update", rng.choice(products), vals]]
    if kind == "add":
        return {}, [["create", None, line_vals(purchase)]]
    if kind == "remove" and len(lines) > 1:
        return {}, [["delete", rng.randrange(len(lines)), None]]
    if kind == "currency":
        return {"currency_id": rng.choice(currencies).id}, []
    if kind == "date":
        day = datetime.date(2024, 1, 1) + datetime.timedelta(rng.randint(0, 300))
        return {"invoice_date": day, "date": day}, []
    if kind == "rounding":
        return {"invoice_cash_rounding_id": rng.choice([False, *cash.ids])}, []
    return {"invoice_payment_term_id": rng.choice([False, *terms.ids])}, []


def commands(move, changes):
    lines = move.invoice_line_ids.sorted("id")
    return [
        Command.create(vals) if what == "create" else Command.update(lines[at].id, vals) if what == "update" else Command.delete(lines[at].id)
        for what, at, vals in changes
    ]


cases, refused = [], 0
while len(cases) < CASES:
    setting = {
        "tax_calculation_rounding_method": rng.choice(["round_globally", "round_globally", "round_per_line"]),
        "account_discount_expense_allocation_id": rng.choice([False, False, discounts.id]), "account_discount_income_allocation_id": rng.choice([False, False, rebates.id]),
    }
    company.write(setting)
    vals = move_vals()
    try:
        with env.cr.savepoint():
            move = env["account.move"].create(vals)
            first = observe(move)
    except (UserError, ValidationError, ZeroDivisionError) as e:
        refused += 1
        continue
    made = [line for line in move.line_ids.sorted("id") if line in move.invoice_line_ids]
    case = {
        "company": enc({k: company[k] for k in setting}), "move": {n: enc(move[n]) for n in MOVE_IN}, "lines": [{n: enc(line[n]) for n in LINE_IN} for line in made],
        "output": first, "edits": [],
    }
    for _ in range(rng.choice([0, 1, 1, 2, 3])):
        values, changes = edit(move)
        write = {**values, **({"invoice_line_ids": commands(move, changes)} if changes else {})}
        try:
            with env.cr.savepoint():
                move.write(write)
                after_edit = observe(move)
        except (UserError, ValidationError, ZeroDivisionError):
            env.invalidate_all()
            continue
        # A new line's defaults are read back; the rest is as given.
        given = [
            [what, at, {n: enc(move.invoice_line_ids.sorted("id")[-1][n]) for n in LINE_IN} if what == "create" else v and {k: enc(x) for k, x in v.items()}]
            for what, at, v in changes
        ]
        case["edits"].append({"move": {k: enc(v) for k, v in values.items()}, "lines": given, "output": after_edit})
    cases.append(case)

# ── the records ─────────────────────────────────────────────────────────────

READ = {
    "account.tax": "name sequence amount amount_type price_include include_base_amount is_base_affected children_tax_ids has_negative_factor invoice_repartition_line_ids refund_repartition_line_ids tax_exigibility cash_basis_transition_account_id analytic tax_group_id company_id country_id type_tax_use",
    "account.tax.repartition.line": "repartition_type factor account_id tag_ids use_in_tax_closing tax_id sequence document_type",
    "account.tax.group": "name sequence preceding_subtotal pos_receipt_label",
    "res.currency": "name rounding decimal_places",
    "res.company": "name currency_id country_id account_fiscal_country_id root_id partner_id account_storno display_invoice_tax_company_currency",
    "account.cash.rounding": "name rounding strategy rounding_method profit_account_id loss_account_id",
    "account.payment.term": "name line_ids early_discount discount_percentage discount_days early_pay_discount_computation",
    "account.payment.term.line": "value value_amount nb_days delay_type days_next_month",
    "account.journal": "type default_account_id non_deductible_account_id",
    "account.account": "code account_type reconcile tax_ids active",
    "product.product": "account_tag_ids taxes_id supplier_taxes_id description_sale description_purchase display_name",
    "res.partner": "name lang commercial_partner_id property_account_receivable_id property_account_payable_id",
    "decimal.precision": "name digits",
    "res.currency.rate": "name currency_id company_id rate",
}
taxes = Tax.union(*pool) | Tax.union(*children)
records = {
    "account.tax": taxes, "account.tax.repartition.line": taxes.invoice_repartition_line_ids | taxes.refund_repartition_line_ids, "account.tax.group": groups,
    "res.currency": env["res.currency"].union(*currencies), "res.company": company, "account.cash.rounding": cash, "product.product": product,
    "account.payment.term": terms, "account.payment.term.line": terms.line_ids, "account.journal": journals, "res.partner": partner | company.partner_id,
    "account.account": env["account.account"].search([("company_ids", "in", company.ids)]), "decimal.precision": env["decimal.precision"].search([]), "res.currency.rate": env["res.currency.rate"].search([("company_id", "in", [False, company.id])]),
}
rows = {m: {str(r.id): {n: enc(r[n]) for n in READ[m].split()} for r in rs.with_company(company)} for m, rs in records.items()}

with open(os.environ["INVOICE_OUT"], "w") as f:
    head = {"source": "odoo", "source_commit": "9cd6f090a8a21d9531c70ceec7f5c51271e24168", "python": list(__import__("sys").version_info[:2]), "company": company.id, "today": enc(fields.Date.context_today(company)), "rows": rows}
    f.write(json.dumps(head) + "\n")
    for case in cases:
        f.write(json.dumps(case) + "\n")
print("RECORDED", len(cases), "refused", refused, "edits", sum(len(c["edits"]) for c in cases))
env.cr.rollback()
