# Records what Odoo's tax engine computes, for crates/od-generated/tests.
#
# Creates a pool of taxes that covers the engine's branches, then runs seeded
# random documents through the calls an invoice makes and writes every result.
# Run through `odoo-bin shell` on a throwaway database with `account` installed:
# creating a company commits. TAX_OUT is the file to write, TAX_CASES and TAX_SEED the size
# and the seed.
import json
import os
import random

from odoo import models
from odoo.fields import Command
from odoo.tools import float_compare, float_repr, float_round, frozendict

rng = random.Random(int(os.environ.get("TAX_SEED", "1")))
CASES = int(os.environ.get("TAX_CASES", "60"))
Tax = env["account.tax"]


exec(open(os.path.join(os.environ["ORACLE"], "pool.py")).read())

# ── the cases ───────────────────────────────────────────────────────────────


def price():
    return rng.choice([
        lambda: round(rng.uniform(0.01, 5), 2), lambda: round(rng.uniform(1, 2000), 2), lambda: float(rng.randint(1, 500)),
        lambda: round(rng.uniform(0.001, 50), 4), lambda: rng.uniform(0, 100), lambda: -round(rng.uniform(1, 300), 2), lambda: 0.0,
        lambda: round(rng.uniform(1e5, 1e8), 2),
    ])()


def exported(line):
    """The amounts a user once set by hand on this line, or on one much like it."""
    manual = {str(t.id): {"tax_amount_currency": 3.33, "tax_amount": 3.03, "base_amount_currency": 20.0, "base_amount": 18.18} for t in line["tax_ids"]._flatten_taxes_and_sort_them()[0]}
    base = {k: v for k, v in line.items() if k not in ("record", "manual_tax_amounts")}
    base = Tax._prepare_base_line_for_taxes_computation({}, **base, manual_total_excluded=rng.choice([None, 18.18]), manual_tax_amounts=manual)
    data = Tax._export_base_line_extra_tax_data(base)
    if rng.random() < 0.3:
        data["quantity"] += 1
    if rng.random() < 0.3:
        data["rate"] *= 2
    return data


def document():
    currency = rng.choice(currencies)
    foreign = currency != eur
    rate = rng.choice([1.0, 1.1, 0.0375, 161.42, round(rng.uniform(0.2, 3), 6)]) if foreign else 1.0
    refund = rng.random() < 0.25
    sign = rng.choice([1, -1])
    # Some totals only differ when every tax of a group is of one kind.
    kind = rng.choice([None, None, None, None, "fixed", "division"])
    favourites = [t for t in pool if t.amount_type == kind] or rng.sample(pool, rng.randint(1, 4))
    out = []
    for _ in range(rng.choice([1, 1, 2, 3, 5])):
        taxes = rng.sample(favourites, rng.randint(0, min(3, len(favourites))))
        line = {
            "price_unit": price(), "quantity": rng.choice([1.0, 1.0, 2.0, 3.0, 0.5, 1.333, 12.0, -1.0, float(rng.randint(1, 99))]),
            "discount": rng.choice([0.0, 0.0, 0.0, 10.0, 33.333, 100.0, 5.5]), "tax_ids": Tax.union(*taxes), "currency_id": currency, "rate": rate, "sign": sign, "is_refund": refund,
            "account_id": income, "partner_id": rng.choice([partner, partner.browse()]), "product_id": rng.choice([product, product.browse()]),
        }
        if rng.random() < 0.2:
            line["special_mode"] = rng.choice(["total_excluded", "total_included"])
        if rng.random() < 0.15:
            line["special_type"] = rng.choice(["global_discount", "down_payment", "non_deductible", "early_payment"])
            line["computation_key"] = rng.choice([None, "k,1", "k,2"])
        if rng.random() < 0.2:
            line["analytic_distribution"] = {"1": 100}
        line["record"] = {}
        if rng.random() < 0.1:
            line["manual_total_excluded_currency"] = round(rng.uniform(1, 100), 2)
        if taxes and rng.random() < 0.15:
            line["manual_tax_amounts"] = {str(t.id): {"tax_amount_currency": round(rng.uniform(0, 20), 2), "base_amount_currency": round(rng.uniform(0, 100), 2)} for t in taxes if t.amount_type != "group"}
            if rng.random() < 0.7 and taxes[0].amount_type != "group":
                line["manual_tax_amounts"][str(taxes[0].id)].update(tax_amount=round(rng.uniform(0, 20), 2), base_amount=round(rng.uniform(0, 100), 2))
        if taxes and rng.random() < 0.3:
            line["record"] = {"_kept": "k", "ignored": 1, "extra_tax_data": exported(line)}
        out.append(line)
    return {
        "method": rng.choice(["round_globally", "round_globally", "round_per_line"]), "currency": currency, "lines": out,
        "cash_rounding": rng.choice([None, None, None, *cash]), "caba_tags": rng.choice([None, None, True, False]),
        "context": rng.choice([{}, {}, {}, {"caba_no_transition_account": True}, {"compute_all_use_raw_base_lines": True}]),
    }


def run(case):
    company.tax_calculation_rounding_method = case["method"]
    T = Tax.with_context(**case["context"])


    def base_lines_of():
        return [T._prepare_base_line_for_taxes_computation(line["record"], **{k: v for k, v in line.items() if k != "record"}) for line in case["lines"]]

    base_lines = base_lines_of()
    T._add_tax_details_in_base_lines(base_lines, company)
    raw = enc(base_lines)
    T._round_base_lines_tax_details(base_lines, company)
    rounded = enc(base_lines)
    caba = {} if case["caba_tags"] is None else {"include_caba_tags": case["caba_tags"]}
    T._add_accounting_data_in_base_lines_tax_details(base_lines, company, **caba)
    accounting = enc(base_lines)
    computed = T._prepare_tax_lines(base_lines, company)
    tax_lines = enc(computed)
    exports = enc([T._export_base_line_extra_tax_data(line) for line in base_lines])
    totals = enc(T._get_tax_totals_summary(base_lines, case["currency"], company, cash_rounding=case["cash_rounding"] or env["account.cash.rounding"]))
    out = {"raw": raw, "rounded": rounded, "accounting": accounting, "tax_lines": tax_lines, "exports": exports, "totals": totals}

    # The same document once its tax lines exist, some of them edited by hand.
    case["edited"] = []
    for line in computed["tax_lines_to_add"]:
        if rng.random() < 0.15:
            continue
        edit = rng.choice([0.0, 0.0, 0.01, -0.02, 1.5])
        case["edited"].append({
            "id": 1000 + len(case["edited"]), "sign": case["lines"][0]["sign"], "currency_id": env["res.currency"].browse(line["currency_id"]),
            "tax_repartition_line_id": env["account.tax.repartition.line"].browse(line["tax_repartition_line_id"]), "group_tax_id": Tax.browse(line["group_tax_id"]),
            "account_id": env["account.account"].browse(line["account_id"]), "partner_id": env["res.partner"].browse(line["partner_id"]),
            "tax_ids": Tax.browse(line["tax_ids"][0][2]), "tax_tag_ids": env["account.account.tag"].browse(line["tax_tag_ids"][0][2]),
            "analytic_distribution": line["analytic_distribution"], "amount_currency": line["amount_currency"] + edit, "balance": line["balance"] + edit,
        })
    base_lines = base_lines_of()
    lines = [T._prepare_tax_line_for_taxes_computation(line) for line in case["edited"]]
    T._add_tax_details_in_base_lines(base_lines, company)
    T._round_base_lines_tax_details(base_lines, company, tax_lines=lines)
    out["edited_rounded"] = enc(base_lines)
    T._add_accounting_data_in_base_lines_tax_details(base_lines, company, **caba)
    out["edited_tax_lines"] = enc(T._prepare_tax_lines(base_lines, company, tax_lines=lines))
    return out


cases = []
for i in range(CASES):
    case = document()
    results = run(case)
    cases.append({"input": enc({**case, "cash_rounding": case["cash_rounding"] or env["account.cash.rounding"]}), "output": results})

# ── the float tools, over ties, noise and every rounding method ──────────────

tools = []
for _ in range(CASES * 4):
    value = rng.choice([
        lambda: rng.randint(-10**6, 10**6) / 1000, lambda: rng.randint(-2000, 2000) / 200, lambda: rng.uniform(-1e3, 1e3), lambda: rng.uniform(-1e12, 1e12),
        lambda: rng.randint(-99, 99) * 0.1 + 0.005, lambda: 0.0, lambda: rng.randint(-20, 20) / 2,
    ])()
    to = rng.choice([{"precision_digits": rng.randint(0, 6)}, {"precision_rounding": rng.choice([0.01, 0.05, 0.5, 1.0, 10.0, 0.001, 5.0, 2.0])}])
    how = rng.choice([{}, {"rounding_method": rng.choice(["HALF-UP", "HALF-DOWN", "HALF-EVEN", "UP", "DOWN"])}])
    tools.append(["float_round", [value], {**to, **how}, float_round(value, **to, **how)])
    near = value + rng.choice([0.0, 0.004, -0.004, 0.006, 1.0, -3.0])
    tools.append(["float_compare", [value, near], to, float_compare(value, near, **to)])
    digits = rng.randint(0, 6)
    tools.append(["float_repr", [value, digits], {}, float_repr(value, digits)])

# ── the records ─────────────────────────────────────────────────────────────

# The values the engine may read. A field left out here makes the Rust run
# fail with its name; every field has its type, so that `in _fields` is right.
READ = {
    "account.tax": "name sequence amount amount_type price_include include_base_amount is_base_affected children_tax_ids has_negative_factor invoice_repartition_line_ids refund_repartition_line_ids tax_exigibility cash_basis_transition_account_id analytic tax_group_id company_id country_id",
    "account.tax.repartition.line": "repartition_type factor account_id tag_ids use_in_tax_closing tax_id sequence document_type",
    "account.tax.group": "name sequence preceding_subtotal pos_receipt_label",
    "res.currency": "name rounding decimal_places",
    "res.company": "name currency_id country_id account_fiscal_country_id tax_calculation_rounding_method",
    "account.cash.rounding": "rounding strategy rounding_method",
    "product.product": "account_tag_ids",
}
TYPES = ("account.account", "account.account.tag", "res.partner", "uom.uom", *READ)
KIND = {"many2one": "relation", "one2many": "relation", "many2many": "relation", "integer": "int", "float": "float", "monetary": "float"}
types = {
    m: {n: (KIND.get(f.type, "scalar"), f.comodel_name) if f.relational else (KIND.get(f.type, "scalar"),) for n, f in sorted(env[m]._fields.items()) if n != "id"}
    for m in TYPES
}
taxes = Tax.union(*pool) | Tax.union(*children)
records = {
    "account.tax": taxes, "account.tax.repartition.line": taxes.invoice_repartition_line_ids | taxes.refund_repartition_line_ids, "account.tax.group": groups,
    "res.currency": env["res.currency"].union(*currencies), "res.company": company, "account.cash.rounding": cash, "product.product": product,
}
rows = {m: {str(r.id): {n: enc(r[n]) for n in READ[m].split()} for r in rs} for m, rs in records.items()}

with open(os.environ["TAX_OUT"], "w") as f:
    head = {"source": "odoo", "source_commit": "9cd6f090a8a21d9531c70ceec7f5c51271e24168", "python": list(__import__("sys").version_info[:2]), "company": company.id, "types": types, "rows": rows, "tools": enc(tools)}
    f.write(json.dumps(head) + "\n")
    for case in cases:
        f.write(json.dumps(case) + "\n")
print("RECORDED", len(cases))
env.cr.rollback()
