# A company with journals, accounts and payment terms, and random invoices and
# changes to them: what record_invoices.py and edit_seed.py have in common.
# Runs in `odoo-bin shell` after `rng` is set.
import datetime

from odoo import models
from odoo.fields import Command
from odoo.tools import frozendict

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

def settings():
    return {
        "tax_calculation_rounding_method": rng.choice(["round_globally", "round_globally", "round_per_line"]),
        "account_discount_expense_allocation_id": rng.choice([False, False, discounts.id]), "account_discount_income_allocation_id": rng.choice([False, False, rebates.id]),
    }

partners, products, positions = [partner], [product], []
exec(open(os.path.join(os.environ["ORACLE"], "invoice_moves.py")).read())
