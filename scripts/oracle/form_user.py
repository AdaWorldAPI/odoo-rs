# Makes the user who fills in the forms: of every company, in the groups of FORM_GROUPS by
# their XML ids with commas between. Prints the id after `USER `. With FORM_MODEL=product.template
# it makes what products are chosen from besides, and some products.
import os

from odoo.fields import Command

groups = [env.ref(xml_id).id for xml_id in ["base.group_user", *os.environ["FORM_GROUPS"].split(",")]]
companies = env["res.company"].search([])
user = env["res.users"].with_context(no_reset_password=True).create({"name": "Fills", "login": "fills", "lang": env.user.lang, "tz": env.user.tz, "company_id": env.company.id, "company_ids": [(6, 0, companies.ids)], "group_ids": [(6, 0, groups)]})
if os.environ.get("FORM_MODEL") == "product.template":
    values = lambda *names, **of: [Command.create({"name": name, **{key: some[at] for key, some in of.items()}}) for at, name in enumerate(names)]
    attributes = env["product.attribute"].create([
        {"name": "Farbe", "value_ids": values("rot", "blau", "grün", default_extra_price=[0, 2.5, 0])},
        {"name": "Größe", "value_ids": values("S", "M", "L")},
        {"name": "Gravur", "create_variant": "no_variant", "value_ids": values("ohne", "eigener Text", is_custom=[False, True])},
        {"name": "Länge", "create_variant": "dynamic", "value_ids": values("1 m", "2 m")},
        {"name": "Zubehör", "create_variant": "no_variant", "display_type": "multi", "value_ids": values("Kissen", "Decke", default_extra_price=[5, 7])},
    ])
    env["product.tag"].create([{"name": "Neu"}, {"name": "Angebot"}])
    lines = lambda *of: [Command.create({"attribute_id": attribute.id, "value_ids": [Command.set(attribute.value_ids[:some].ids)]}) for attribute, some in of]
    products = env["product.template"].create([
        {"name": "Regal", "default_code": "R 1", "barcode": "4006381333931", "list_price": 120, "standard_price": 80.5},
        {"name": "Hemd", "list_price": 30, "attribute_line_ids": lines((attributes[0], 2), (attributes[1], 3))},
        {"name": "Kette", "list_price": 90, "attribute_line_ids": lines((attributes[0], 1), (attributes[2], 2), (attributes[3], 2))},
        {"name": "Montage", "type": "service", "list_price": 55, "company_id": env.company.id},
    ])
    combos = env["product.combo"].create([{"name": name, "combo_item_ids": [Command.create({"product_id": product.product_variant_ids[0].id})]} for name, product in (("Wahl", products[0]), ("Farben", products[1]))])
    # What is written of the first in each language, of which the terms are paired.
    for lang, _name in env["res.lang"].get_installed():
        products[0].with_context(lang=lang).description = "<p>one</p><p>The best of all</p>"
    for lang, _name in env["res.lang"].get_installed():
        if lang != "en_US":
            products[0].update_field_translations("description", {lang: {"one": "eins %s" % lang, "The best of all": "Das <b>Beste</b> von allen"}}, source_lang=lang)
    env["product.template"].create({"name": "Paket", "type": "combo", "purchase_ok": False, "list_price": 199, "combo_ids": [Command.set(combos.ids)]})
    wood = env["product.category"].create({"name": "Holz"})
    env["product.category"].create({"name": "Eiche", "parent_id": wood.id})
    some = env["product.pricelist"].create([{"name": "Händler"}, {"name": "Aktion", "currency_id": env.ref("base.USD").id}])
    env["product.pricelist.item"].create({"pricelist_id": some[0].id, "product_tmpl_id": products[0].id, "applied_on": "1_product", "compute_price": "percentage", "percent_price": 5})
env.cr.commit()
print("USER", user.id)
