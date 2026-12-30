# A company to look at, with invoices and bills that are made up. Run through
# `odoo-bin shell` on a new database with `account` and `l10n_de`.
import datetime
import os
import random
import secrets

from odoo import Command

rng = random.Random(19)
today = datetime.date.today()
env["ir.config_parameter"].set_param("ir_attachment.location", "db")
env["ir.attachment"].force_storage()
germany = env.ref("base.de")
company = env.company
env["res.lang"]._activate_lang("de_DE")
company.write({
    "name": "Muster Handwerk GmbH", "street": "Beispielstraße 1", "zip": "10115", "city": "Berlin", "country_id": germany.id,
    "vat": "DE136695976", "email": "info@example.com", "phone": "+49 30 000000", "currency_id": env.ref("base.EUR").id,
})
if company.chart_template != "de_skr03":
    env["account.chart.template"].try_loading("de_skr03", company=company, install_demo=False)
company.partner_id.lang = "de_DE"
# Nobody signs in to Odoo with it: the pages have a sign-in of their own.
clerk = env.ref("base.user_admin")
clerk.write({"name": "Erika Beispiel", "lang": "de_DE", "tz": "Europe/Berlin", "password": secrets.token_urlsafe(32), "group_ids": [Command.link(env.ref(g).id) for g in ("account.group_account_manager", "account.group_validate_bank_account")]})
env["res.partner.bank"].with_user(clerk).create({"acc_number": "DE89370400440532013000", "partner_id": company.partner_id.id, "allow_out_payment": True})


def partner(name, street, city, **more):
    return env["res.partner"].create({"name": name, "is_company": True, "street": street, "zip": "10000", "city": city, "country_id": germany.id, "lang": "de_DE", "email": "rechnung@example.com", **more})


customers = [partner("Musterbau AG", "Musterweg 2", "Berlin"), partner("Café Beispiel", "Probeallee 5", "Potsdam"), partner("Hausverwaltung Test", "Testplatz 9", "Leipzig"), partner("Schule am Beispielsee", "Seeweg 3", "Hamburg")]
suppliers = [partner("Großhandel Muster", "Lagerstraße 7", "Hannover"), partner("Werkzeug Probe KG", "Industrieweg 4", "Kassel")]
sold = [("Montage, Stunde", 68.0), ("Anfahrt", 35.0), ("Dichtung 40 mm", 4.9), ("Armatur, Edelstahl", 189.0), ("Wartungsvertrag, Monat", 120.0)]
bought = [("Kupferrohr, 5 m", 41.5), ("Schrauben, 100 Stück", 7.8), ("Bohrmaschine", 249.0)]
terms = env.ref("account.account_payment_term_30days")
moves = env["account.move"]
for number in range(48):
    bill = number % 4 == 3
    refund = number % 12 == 6
    day = today - datetime.timedelta(days=100 - 2 * number)
    lines = [Command.create({"name": name, "price_unit": price, "quantity": rng.choice([1, 1, 2, 3, 8])}) for name, price in rng.sample(bought if bill else sold, rng.choice([1, 2, 3]))]
    kind = "in_invoice" if bill else "out_refund" if refund else "out_invoice"
    moves += moves.create({"move_type": kind, "partner_id": rng.choice(suppliers if bill else customers).id, "invoice_date": day, "invoice_payment_term_id": False if refund else terms.id, "invoice_line_ids": lines, "invoice_user_id": clerk.id, **({"ref": f"ER-{1000 + number}"} if bill else {})})
# The last ones stay drafts, for the buttons.
posted = moves[:36]
posted.action_post()
for move in posted.filtered(lambda m: m.move_type == "out_invoice")[:14]:
    env["account.payment.register"].with_context(active_model="account.move", active_ids=move.ids).create({"payment_date": move.invoice_date_due if move.invoice_date_due <= today else today})._create_payments()
moves[36].button_cancel()
env.cr.commit()
print("SEEDED", len(moves), clerk.id, company.id)
