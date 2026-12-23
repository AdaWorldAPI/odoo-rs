# What the recorders share: an encoding that keeps types, and a company with a
# pool of taxes that covers the engine's branches. Executed by a recorder, in
# its namespace.

def enc(v):
    """A value with its type: floats by repr, which is exact."""
    if v is None or isinstance(v, (bool, str, int)):
        return v
    if isinstance(v, float):
        return {"f": repr(v)}
    if isinstance(v, models.Model):
        return {"m": v._name, "ids": v.ids}
    if isinstance(v, frozendict):
        return {"fd": [[enc(k), enc(x)] for k, x in v.items()]}
    if isinstance(v, dict):
        return {"d": [[enc(k), enc(x)] for k, x in v.items()]}
    if isinstance(v, tuple):
        return {"t": [enc(x) for x in v]}
    if isinstance(v, set):
        return {"s": sorted((enc(x) for x in v), key=repr)}
    if callable(v):
        return {"fn": True}
    return [enc(x) for x in v]


usd, eur = env.ref("base.USD"), env.ref("base.EUR")
company = env["res.company"].create({"name": "Tax oracle", "country_id": env.ref("base.be").id, "currency_id": eur.id})
# The country queued the load of its chart of accounts, which would replace ours.
env.cr.precommit.clear()
env = env(context=dict(env.context, allowed_company_ids=[company.id]))
Tax = env["account.tax"]


def account(code, kind, **vals):
    return env["account.account"].create({"code": code, "name": code, "account_type": kind, "company_ids": [Command.set(company.ids)], **vals})


collected, second, transition = (account(f"4510{i:02}", "liability_current", reconcile=True) for i in range(3))
income = account("700100", "income")
tags = env["account.account.tag"].create([{"name": n, "applicability": "taxes", "country_id": company.country_id.id} for n in ("base+", "tax+", "base-", "tax-", "split", "product")])
groups = env["account.tax.group"].create([
    {"name": "VAT", "sequence": 10, "company_id": company.id},
    {"name": "Eco", "sequence": 5, "company_id": company.id},
    {"name": "Late", "sequence": 20, "company_id": company.id, "preceding_subtotal": "PRE SUBTOTAL"},
])


def lines(*parts, base=0, tax=1):
    """Repartition: the base line, then (factor, account, tag) for each part."""
    return [Command.clear(), Command.create({"repartition_type": "base", "tag_ids": [Command.set(tags[base].ids)]})] + [
        Command.create({"repartition_type": "tax", "factor_percent": f, "account_id": a and a.id, "tag_ids": [Command.set((tags[tax] | t).ids)]})
        for f, a, t in parts
    ]


none = env["account.account.tag"]
whole = [(100, collected, none)]


def tax(name, amount, kind="percent", parts=whole, group=0, **vals):
    return Tax.create({
        "name": name, "amount": amount, "amount_type": kind, "company_id": company.id, "type_tax_use": "sale",
        "country_id": company.country_id.id, "tax_group_id": groups[group].id,
        "invoice_repartition_line_ids": lines(*parts), "refund_repartition_line_ids": lines(*parts, base=2, tax=3), **vals,
    })


incl = {"price_include_override": "tax_included"}
company.tax_exigibility = True
split = [(33.33, collected, tags[4]), (33.33, second, none), (33.34, None, none)]
reverse = [(100, collected, none), (-100, second, none)]
pool = [
    tax("21%", 21, sequence=10), tax("6%", 6, sequence=11), tax("5.5%", 5.5, sequence=12), tax("0%", 0, sequence=13),
    tax("21% incl", 21, sequence=20, **incl), tax("6% incl", 6, sequence=21, **incl),
    tax("10% incl, base", 10, sequence=22, include_base_amount=True, **incl),
    tax("10% excl, base", 10, sequence=5, include_base_amount=True, group=1),
    tax("8% not affected", 8, sequence=30, is_base_affected=False, group=2),
    tax("fixed 1.37", 1.37, "fixed", sequence=3, include_base_amount=True, group=1),
    tax("fixed 0.05 incl", 0.05, "fixed", sequence=4, include_base_amount=True, group=1, **incl),
    tax("fixed 2", 2, "fixed", sequence=40),
    tax("division 20%", 20, "division", sequence=15), tax("division 9% incl", 9, "division", sequence=16, **incl),
    tax("division 25% base", 25, "division", sequence=6, include_base_amount=True, group=2),
    tax("reverse charge 21%", 21, parts=reverse, sequence=25),
    tax("reverse charge 17% incl", 17, parts=reverse, sequence=26, **incl),
    tax("split 19%", 19, parts=split, sequence=27), tax("half due 21%", 21, parts=[(50, collected, none), (50, None, tags[4])], sequence=28),
    tax("withholding -15%", -15, sequence=50, group=2),
    tax("on payment 20%", 20, sequence=29, tax_exigibility="on_payment", cash_basis_transition_account_id=transition.id),
    tax("analytic 12%", 12, sequence=31, analytic=True),
]
children = [tax("g fixed 1", 1, "fixed", sequence=1, include_base_amount=True, type_tax_use="none", group=1), tax("g 12%", 12, sequence=2, type_tax_use="none"), tax("g 3% late", 3, sequence=3, type_tax_use="none", group=2)]
pool.append(Tax.create({"name": "group", "amount_type": "group", "amount": 0, "company_id": company.id, "type_tax_use": "sale", "sequence": 8, "country_id": company.country_id.id, "tax_group_id": groups[0].id, "children_tax_ids": [Command.set([t.id for t in children])]}))

product = env["product.product"].create({"name": "tagged", "account_tag_ids": [Command.set(tags[5].ids)]})
partner = env["res.partner"].create({"name": "A customer"})
currencies = [eur, eur, eur, usd] + [env["res.currency"].with_context(active_test=False).search([("name", "=", n)]) for n in ("JPY", "BHD", "CHF")]
currencies[-1].rounding = 0.05
cash = env["account.cash.rounding"].create([
    {"name": "0.05", "rounding": 0.05, "strategy": "add_invoice_line", "rounding_method": "HALF-UP", "profit_account_id": income.id, "loss_account_id": income.id},
    {"name": "1.00 on the tax", "rounding": 1.0, "strategy": "biggest_tax", "rounding_method": "UP"},
])
env.flush_all()

