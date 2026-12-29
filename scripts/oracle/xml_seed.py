# Fills a database with posted invoices that an electronic invoice has much to say
# of: companies and customers of many countries, with and without numbers and
# addresses, taxes of every category, discounts, rounding, terms and accounts.
#
# Run through `odoo-bin shell`. XML_MOVES is how many, 200 if it is not set.
import os
import random

from odoo.fields import Command, Date

draw = random.Random(11)
env = env(context=dict(env.context, no_vat_validation=True, tracking_disable=True, lang="en_US"))
cr = env.cr
env.ref("base.JPY").active = True
# Numbers that hold, and some that do not.
VATS = {
    "BE": ["BE0477472701", "BE0202239951", "0477472701", "BE1234"], "NL": ["NL000099998B57", "NL123456782B90"], "DE": ["DE136695976", "DE 136 695 976"],
    "NO": ["NO917422469MVA", "917422469", "NO123"], "SE": ["SE123456789701"], "DK": ["DK12345674", "12345674"], "FR": ["FR23334175221", "FR40303265045"],
    "AU": ["83914571673"], "NZ": ["49-098-576"], "SG": ["201131415A", "M2-1234567-K"], "LU": ["LU12345613"], "IT": ["IT00465840031"], "ES": ["ESA12345674", "ESB2795994J"],
    "CH": ["CHE-123.456.788 TVA"], "GB": ["GB123456782"], "HU": ["12345676-1-11", "HU12345676"], "FI": ["FI12345671"], "GR": ["EL123456783"], "AT": ["ATU12345675"],
    "US": ["33-1234567"], "IN": ["36AAAAA1111A1ZA"], "JP": ["T7000012050002"], "MY": ["C2584563200"], "RO": ["RO1234567897"], "HR": ["HR01234567896"],
}
REGISTRIES = {"BE": "0477472701", "NL": "82777822", "SE": "5560360793", "LU": "B123456", "FR": "33417522101010", "DK": "12345674", "NZ": "9429047488083", "NO": "917422469"}
ADDRESSES = {"NL": [("0106", "82777822"), ("0190", "00000001003214345000")], "BE": [("0208", "0477472701"), ("9925", "be0477472701")], "DK": [("0184", "12345674"), ("0198", "DK12345674")], "DE": [("9930", "DE136695976"), ("0204", "04011000-12345-03")], "FR": [("0009", "33417522101010"), ("0009", "11000201100044")], "NO": [("0192", "917422469")], "AU": [("0151", "83914571673")], "SG": [("0195", "SGUEN201131415A")], "NZ": [("0088", "9429047488083")]}
ZIPS = {"ES": ["35001", "38001", "51001", "28001"], "NL": ["1234 AB"], "GB": ["W1A 1AA"]}
FORMS = ["facturx", "ubl_bis3", "zugferd", "xrechnung", "nlcius", "ubl_a_nz", "ubl_sg"]
country = {c.code: c for c in env["res.country"].search([("code", "in", list(VATS))])}


def some(of, how=0.7):
    return draw.choice(of) if draw.random() < how else False


def who(code, name, **more):
    vat = some(VATS[code], 0.85)
    states = env["res.country.state"].search([("country_id", "=", country[code].id)], limit=3)
    vals = {
        "name": name, "country_id": country[code].id, "vat": vat, "street": some(["Rue du \"Test\" 1 & 2", "Main <St> 5"]), "street2": some(["Floor 3"], 0.3),
        "city": some(["Zürich", "Town"], 0.9), "zip": some(ZIPS.get(code, ["1000", "50667"]), 0.9), "state_id": states and some(states.ids, 0.6), "email": some(["a@x.example"], 0.8),
        "phone": some(["+32 2 290 34 90", "0471 12 34 56"], 0.8), "ref": some(["R-1", "ref & co"], 0.3), "company_registry": REGISTRIES.get(code) if draw.random() < 0.8 else False, **more,
    }
    partner = env["res.partner"].create(vals)
    if at := some(ADDRESSES.get(code, [("0088", "9429047488083")]), 0.7):
        partner.write({"peppol_eas": at[0], "peppol_endpoint": at[1]})
    if form := some(FORMS, 0.6):
        partner.invoice_edi_format = form
    return partner


# Companies, one of each country that something is said of.
companies = env["res.company"].browse()
# Odoo has more to say of a German one with the addon of its country, which is
# refused without it.
for code in ("BE", "NL", "AT", "NO", "SE", "DK", "FR", "AU", "NZ", "SG", "LU", "IT", "ES", "GB", "HU"):
    like = who(code, f"{code} Company", is_company=True)
    # Otherwise Odoo installs the addon of the country.
    company = env["res.company"].with_context(install_mode=True).create({"name": f"{code} Company", "partner_id": like.id, "country_id": country[code].id, "currency_id": env.ref(draw.choice(["base.EUR", "base.USD"])).id})
    env["account.chart.template"].with_context(install_mode=True).try_loading("generic_coa", company=company, install_demo=False)
    company.account_fiscal_country_id = country[code]
    companies += company.with_context(install_mode=False)
env.user.company_ids += companies
env.user.company_id = companies[0]
env = env(context=dict(env.context, allowed_company_ids=companies.ids))
categories = dict(env["account.tax"]._fields["ubl_cii_tax_category_code"].selection)
reasons = [code for code, _ in env["account.tax"]._fields["ubl_cii_tax_exemption_reason_code"].selection]

customers = []
for code in VATS:
    for kind in range(2):
        firm = who(code, f"{code} customer {kind} <&>", is_company=kind == 0, lang="en_US")
        customers.append(firm)
        if kind == 0:
            customers.append(who(code, f"Contact at {code}", parent_id=firm.id, type=draw.choice(["contact", "invoice", "delivery"])))
        for number in ("BE71096123456769", "DE89370400440532013000", "1234567890")[: draw.randint(0, 2)]:
            env["res.partner.bank"].create({"acc_number": number, "partner_id": firm.id, "bank_id": some(env["res.bank"].create({"name": "B & B", "bic": "GEBABEBB"}).ids)})

units = env["uom.uom"].search([], order="id").ids
products = env["product.product"].create([
    {"name": "Thing <1>", "default_code": "T-1", "barcode": "5400000000003", "description_sale": "Sold & done"},
    {"name": "Work", "type": "service"},
    {"name": "Wood", "default_code": "W", "type": "consu"},
])
setups = {}
for company in companies:
    own = env(context=dict(env.context, allowed_company_ids=[company.id])).user.with_company(company).env
    taxes = own["account.tax"]
    vals = [{"name": f"{rate}% {code or ''}", "amount": rate, "ubl_cii_tax_category_code": code, "ubl_cii_tax_exemption_reason_code": rate == 0 and some(reasons), "invoice_legal_notes": some(["<p>By law</p>"], 0.3)} for rate, code in [(21, "S"), (6, False), (0, False)] + [(0, code) for code in categories if code != "S"] + [(7, "L"), (4, "M"), (22, "B")]]
    taxes = taxes.create([{**v, "company_id": company.id, "type_tax_use": "sale", "country_id": company.account_fiscal_country_id.id, "tax_group_id": own["account.tax.group"].create({"name": v["name"], "company_id": company.id, "country_id": company.account_fiscal_country_id.id}).id} for v in vals])
    included = taxes[0].copy({"name": "21% in", "price_include_override": "tax_included"})
    fixed = own["account.tax"].create({"name": "Recupel", "amount_type": "fixed", "amount": 1.5, "include_base_amount": True, "sequence": 0, "company_id": company.id, "country_id": company.account_fiscal_country_id.id, "tax_group_id": taxes[0].tax_group_id.id})
    withheld = own["account.tax"].create({"name": "-10%", "amount": -10, "company_id": company.id, "country_id": company.account_fiscal_country_id.id, "tax_group_id": taxes[0].tax_group_id.id})
    banks = own["res.partner.bank"].create([{"acc_number": n, "partner_id": company.partner_id.id, "allow_out_payment": True, "bank_id": b} for n, b in (("BE71096123456769", env["res.bank"].create({"name": "Bank & Co", "bic": "KREDBEBB"}).id), ("NO9386011117947", False))])
    terms = own["account.payment.term"].create([
        {"name": "30 <days>", "line_ids": [Command.create({"value": "percent", "value_amount": 100, "nb_days": 30})]},
        {"name": "Halves", "line_ids": [Command.create({"value": "percent", "value_amount": 50, "nb_days": 0}), Command.create({"value": "percent", "value_amount": 50, "nb_days": 60})]},
        *({"name": f"2% if soon, {how}", "early_discount": True, "discount_percentage": 2, "discount_days": 7, "early_pay_discount_computation": how, "line_ids": [Command.create({"value": "percent", "value_amount": 100, "nb_days": 30})]} for how in ("included", "excluded", "mixed")),
    ])
    account = own["account.account"].search([("account_type", "=", "income")], limit=1)
    rounding = own["account.cash.rounding"].create([{"name": how, "rounding": 0.05, "strategy": how, "rounding_method": "HALF-UP", "profit_account_id": account.id, "loss_account_id": account.id} for how in ("biggest_tax", "add_invoice_line")])
    setups[company] = own, taxes, included, fixed, withheld, banks, terms, rounding

made = failed = 0
for n in range(int(os.environ.get("XML_MOVES", 200))):
    company = companies[n % len(companies)]
    own, taxes, included, fixed, withheld, banks, terms, rounding = setups[company]
    lines = []
    for _ in range(draw.randint(1, 4)):
        of = [draw.choice(taxes[:3] if draw.random() < 0.6 else taxes).id] if draw.random() < 0.9 else []
        if draw.random() < 0.1:
            of = [included.id]
        if draw.random() < 0.15:
            of.insert(0, fixed.id)
        if draw.random() < 0.08:
            of.append(withheld.id)
        lines.append(Command.create({
            "product_id": some(products.ids, 0.6), "name": draw.choice(["A line", "Two\nlines & <more>", "Thing <1>", "x" * 120]), "quantity": draw.choice([1, 2, 3.333, 12, -1] if lines else [1, 5, 2.5]),
            "price_unit": draw.choice([100, 0.333, 19.99, 1234.565, 1000000, 0]), "discount": draw.choice([0, 0, 0, 10, 33.33, 100]), "tax_ids": [Command.set(of)],
            **({"product_uom_id": draw.choice(units)} if draw.random() < 0.3 else {}),
        }))
    kind = draw.choice(["out_invoice", "out_invoice", "out_refund"])
    customer, other = draw.choice(customers), draw.choice(customers)
    vals = {
        "move_type": kind, "company_id": company.id, "partner_id": customer.id, "partner_shipping_id": some([other.id, customer.id], 0.5) or customer.id, "invoice_date": Date.to_date("2025-03-15"),
        "currency_id": env.ref(draw.choice(["base.EUR", "base.EUR", "base.USD", "base.JPY"])).id, "invoice_line_ids": lines, "invoice_payment_term_id": some(terms.ids, 0.6),
        "invoice_cash_rounding_id": some(rounding.ids, 0.2), "ref": some(["PO 1 & 2", "ref"], 0.6), "narration": some(["<p>Thanks &amp; bye</p>", "<p><br></p>"], 0.4), "payment_reference": some(["+++000/0000/00196+++"], 0.4),
        "invoice_origin": some(["S00001,S00002"], 0.3), "partner_bank_id": some(banks.ids, 0.8) if kind == "out_invoice" else False, "delivery_date": some([Date.to_date("2025-03-10")], 0.4),
    }
    try:
        with cr.savepoint():
            move = own["account.move"].create(vals)
            move.action_post()
            made += 1
    except Exception as e:
        failed += 1
        if failed < 6:
            print("FAILED", type(e).__name__, str(e)[:300])
print("SEEDED", made, "of", made + failed)
cr.commit()
