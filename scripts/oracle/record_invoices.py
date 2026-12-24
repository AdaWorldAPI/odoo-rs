# Records what Odoo makes of random invoices, for crates/od-invoice/tests.
#
# Creates each invoice through the ORM, reads every journal item and total back,
# then changes the invoice a few times and reads it again. Run like
# record_tax.py; INVOICE_OUT, INVOICE_CASES and INVOICE_SEED are the file, the
# size and the seed.
import json
import os
import random

from odoo import fields
from odoo.exceptions import UserError, ValidationError

rng = random.Random(int(os.environ.get("INVOICE_SEED", "1")))
CASES = int(os.environ.get("INVOICE_CASES", "60"))

exec(open(os.path.join(os.environ["ORACLE"], "invoice_pool.py")).read())

# ── the cases ───────────────────────────────────────────────────────────────

LINE_IN = "display_type name price_unit quantity discount tax_ids account_id partner_id product_id product_uom_id analytic_distribution deductible_amount sequence extra_tax_data".split()
LINE_OUT = """display_type name account_id partner_id currency_id balance amount_currency debit credit tax_base_amount tax_repartition_line_id tax_line_id
    tax_group_id group_tax_id tax_ids tax_tag_ids date_maturity discount_date discount_balance discount_amount_currency price_unit quantity discount price_subtotal
    price_total sequence amount_residual amount_residual_currency reconciled is_storno analytic_distribution currency_rate is_refund""".split()
MOVE_IN = """move_type state company_id journal_id partner_id commercial_partner_id currency_id invoice_date date invoice_payment_term_id invoice_cash_rounding_id
    fiscal_position_id payment_reference ref taxable_supply_date inalterable_hash is_storno reversed_entry_id
    partner_shipping_id invoice_user_id narration invoice_incoterm_id incoterm_location invoice_partner_display_name auto_post_until checked
    delivery_date preferred_payment_method_line_id partner_bank_id""".split()
MOVE_OUT = """amount_untaxed amount_tax amount_total amount_residual amount_untaxed_signed amount_untaxed_in_currency_signed amount_tax_signed amount_total_signed
    amount_total_in_currency_signed amount_residual_signed invoice_date_due invoice_currency_rate direction_sign tax_totals""".split()


cases, refused = [], 0
while len(cases) < CASES:
    setting = settings()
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
    "account.journal": "type default_account_id non_deductible_account_id suspense_account_id",
    "account.account": "code account_type reconcile tax_ids active currency_id name",
    "product.product": "account_tag_ids taxes_id supplier_taxes_id description_sale description_purchase display_name",
    "res.partner": "name lang commercial_partner_id property_account_receivable_id property_account_payable_id property_inbound_payment_method_line_id property_outbound_payment_method_line_id category_id",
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
