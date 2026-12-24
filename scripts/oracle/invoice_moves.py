# Random invoices and changes to them, over the records invoice_pool.py makes
# (`pool`, `terms`, `currencies`, ...), which must have those names.
import datetime

from odoo.fields import Command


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
        vals["product_id"] = rng.choice(products).id
    if positions and rng.random() < 0.5:
        # What it does not say comes from the product, by the fiscal position.
        vals["product_id"] = rng.choice(products).id
        for name in rng.choice([["tax_ids"], ["account_id"], ["tax_ids", "account_id"], ["tax_ids", "account_id", "price_unit", "name"]]):
            del vals[name]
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
        "move_type": kind, "partner_id": rng.choice(partners).id, "invoice_date": day, "date": day, "currency_id": rng.choice(currencies).id,
        "invoice_payment_term_id": rng.choice([False, *terms.ids]), "invoice_cash_rounding_id": rng.choice([False, False, False, *cash.ids]),
        **({"fiscal_position_id": rng.choice(positions).id} if positions and rng.random() < 0.2 else {}),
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
    own = [i for i, line in enumerate(lines) if line.display_type == "product"]
    kind = rng.choice(["price", "price", "taxes", "add", "remove", "currency", "term", "date", "rounding", "discount"] + ["partner"] * (len(partners) > 1))
    if positions and rng.random() < 0.15:
        return {"fiscal_position_id": rng.choice([False, *(p.id for p in positions)])}, []
    if kind == "partner":
        return {"partner_id": rng.choice(partners).id}, []
    if kind in ("price", "taxes", "discount") and own:
        vals = {"price": {"price_unit": price()}, "discount": {"discount": rng.choice([0.0, 12.5])}, "taxes": {"tax_ids": [Command.set(Tax.union(*rng.sample(pool, rng.randint(0, 2))).ids)]}}[kind]
        return {}, [["update", rng.choice(own), vals]]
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
