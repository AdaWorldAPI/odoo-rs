# Makes users who see different lists of moves, payments, contacts
# and products, and says what Odoo's client shows each of
# them: the lists in the menu, and of each its columns and its first lines. Run through
# `odoo-bin shell` on a copy of a database, by menus_parity.sh. What the client does with
# the menu and an action is done here once more: it takes the menus that are visible, the
# view for the context of the action, and the domain with the filters that it sets. Then
# somebody chooses other filters, one and two at a time, and looks for texts, and opens
# some of the moves, whose form has lines in its tabs, and some of the others, of which it
# says what the whole form shows. What somebody chooses in a filter by a period is asked of
# the client itself, in a browser (menus_client.mjs). ORACLE is the directory of this script.
import ast
import collections
import json
import math
import os
import subprocess
from types import SimpleNamespace

from lxml import etree
from dateutil.relativedelta import relativedelta
from odoo import Command, fields
from odoo.fields import Domain
from odoo.tests.form import Form
from odoo.tools import date_utils, float_round, format_date, formatLang, html2plaintext
from odoo.tools.translate import code_translations

LINES = 30
OPENED = 5
MOVE = "account.move"
OTHERS = ("account.payment", "res.partner", "product.template")
# What the client makes more of than a value: pictures, activities, counts.
WIDGETS = ("image", "contact_image", "list_activity", "contact_statistics", "statinfo", "x2many_buttons", "boolean_favorite", "activity_exception")


def shown(record, name, node=None):
    field, value = record._fields[name], record[name]
    if field.type in ("float", "integer") and node is not None and node.get("widget") == "monetary":
        # As `MonetaryField` of the web client.
        options = ast.literal_eval(node.get("options") or "{}")
        currency = record[options.get("currency_field", "currency_id")]
        if not options.get("field_digits"):
            return currency.format(value)
        amount = number(record.env, value, field)
        return f"{amount}\N{NO-BREAK SPACE}{currency.symbol}" if currency.position == "after" else f"{currency.symbol}\N{NO-BREAK SPACE}{amount}"
    if field.type == "boolean":
        return "✓" if value else ""
    if field.type == "many2one":
        return value.display_name or ""
    if field.type == "date":
        return format_date(record.env, value) if value else ""
    if field.type == "monetary":
        return record[field.get_currency_field(record)].format(value)
    if field.type == "selection":
        return dict(field._description_selection(record.env)).get(value, "")
    if field.type == "many2many":
        return ", ".join(value.mapped("display_name"))
    if field.type == "float":
        return number(record.env, value, field)
    return value or ""


def number(env, value, field):
    """ As `formatFloat` of the web client: the digits of the field, or as many as it
    takes, up to six and to what a float has, with a half away from zero. """
    digits, least = field.get_digits(env), field.get_min_display_digits(env)
    most = digits[1] if digits else 6 if least else 2
    most = min(most, max(14 - (math.floor(math.log10(abs(value))) + 1 if value else 1), 0))
    value = float_round(value, precision_digits=most, rounding_method="HALF-UP")
    after = f"{value:.{most}f}".partition(".")[2].rstrip("0")
    return formatLang(env, value, digits=max(len(after), least or most))


NOTES = ("line_section", "line_subsection", "line_note")


def of_section(lines, at, name):
    """ What a section adds up, as `getFormattedValue` of the web client. """
    ends = NOTES[:1] if lines[at].display_type == "line_section" else NOTES[:2]
    total = 0
    for line in lines[at + 1:]:
        if line.display_type in ends:
            break
        total += line[name] if line.display_type != "line_subsection" else 0
    return total


def totals(move):
    """ What the client writes below the lines, by tax_totals.xml and account_payment.xml. """
    messages = {message["id"]: message["string"] for message in code_translations.get_web_translations("account", move.env.lang)["messages"]}
    said = lambda text: messages.get(text, text)
    rows, own = [], move.currency_id
    if taxes := move.tax_totals:
        for subtotal in taxes["subtotals"]:
            rows.append([subtotal["name"], own.format(subtotal["base_amount_currency"])])
            rows += [[group["group_name"], own.format(group["tax_amount_currency"])] for group in subtotal["tax_groups"]]
        if "cash_rounding_base_amount_currency" in taxes:
            rows.append([said("Rounding"), own.format(taxes["cash_rounding_base_amount_currency"])])
        rows.append([said("Total"), own.format(taxes["total_amount_currency"])])
    for paid in (move.invoice_payments_widget or {"content": []})["content"]:
        on = f"{said('Reversed on') if paid['is_refund'] else said('Paid on')} {format_date(move.env, paid['date'])}"
        rows.append([said("Exchange Difference") if paid["is_exchange"] else on, move.env["res.currency"].browse(paid["currency_id"]).format(paid["amount"])])
    return [*rows, [move.fields_get(["amount_residual"])["amount_residual"]["string"], own.format(move.amount_residual)]]


def tabs(move):
    """ The tabs with lines, as the client makes them of the form. """
    form, shown_tabs = etree.fromstring(move.get_view(move.env.ref("account.view_move_form").id, "form")["arch"]), []
    fields, own = move.line_ids.fields_get(attributes=["string"]), {name: move[name] for name in ("move_type", "state", "payment_state", "company_price_include", "is_sale_installed")}
    bill, invoice = (move.move_type in [f"{way}_{kind}" for kind in ("invoice", "refund", "receipt")] for way in ("in", "out"))
    for page in form.iterfind(".//notebook/page"):
        field = next((node for node in page.iterfind("field") if node.get("name") in ("invoice_line_ids", "line_ids")), None)
        if field is None or any(eval(node.get("invisible") or "False", {}, own) for node in (page, field)):
            continue
        columns = []
        for node in field.find("list").iterfind("field"):
            optional = node.get("optional")
            if optional == "conditional":
                optional = "hide" if bill and node.get("name") == "product_id" or invoice and not move.is_sale_installed else "show"
            # What the analytic widget shows is not here yet.
            if optional == "hide" or node.get("widget") in ("handle", "analytic_distribution") or eval(node.get("column_invisible") or "False", {"parent": SimpleNamespace(**own), "context": {}}):
                continue
            columns.append(node)
        names, added = [node.get("name") for node in columns], [name for name in (field.get("aggregated_fields") or "").split(",") if name]
        title = "product_id" if "product_id" in names else "name"
        if title == "product_id":
            columns = [node for node in columns if node.get("name") != "name"]
        lines, rows = move[field.get("name")].sorted("sequence, id"), []
        for at, line in enumerate(lines):
            row = []
            for node in columns:
                name = node.get("name")
                if added and line.display_type in NOTES:
                    if name == title:
                        row.append(line.name or "")
                    elif name in added and line.display_type != "line_note":
                        row.append(line.currency_id.format(of_section(lines, at, name)))
                elif eval(node.get("invisible") or "False", {}, {"display_type": line.display_type}):
                    row.append("")
                elif name == "product_id":
                    product = line.product_id.display_name or ""
                    row.append(f"{product} {(line.name or '').replace(product, '', 1)}")
                else:
                    row.append(shown(line, name))
            rows.append(row)
        sums = [move.company_currency_id.format(sum(lines.mapped(node.get("name")))) if node.get("sum") else "" for node in columns]
        shown_tabs.append({
            "caption": page.get("string"), "columns": [node.get("string") or fields[node.get("name")]["string"] for node in columns],
            "lines": rows, "sums": sums if lines and any(sums) else [],
            "totals": totals(move) if field.get("name") == "invoice_line_ids" and move.payment_state != "invoicing_legacy" else [],
        })
    return shown_tabs


def of_form(form, name, node):
    """ A field as the form shows it, whose relations have the names that it asks for. """
    record, field = form._record, form._record._fields[name]
    if field.type == "html":
        return html2plaintext(record[name] or "")
    if field.type not in ("many2one", "many2many", "one2many"):
        return shown(record, name, node)
    [read] = record.web_read({name: {"fields": {"display_name": {}}, "context": form._get_context(name)}})
    return ", ".join(one["display_name"] or "" for one in (read[name] if field.type != "many2one" else [read[name]] if read[name] else []))


def of_cards(cards, lines):
    """ What a card of each line says, as a table without the columns that are empty. """
    cells = [cell for cell in cards.iterfind(".//templates//field") if cell.get("widget") not in WIDGETS]
    texts = lines.fields_get(attributes=["string"])

    def said(line, cell):
        raw = {name: line[name].id if line._fields[name].type == "many2one" else line[name] for name in ("name", "type", "is_company", "function", "email", "phone", "city", "country_id")}
        record = SimpleNamespace(**{name: SimpleNamespace(raw_value=value) for name, value in raw.items()})
        around = [cell, *(up for up in cell.iterancestors() if cards in up.iterancestors())]
        hidden = any(eval(node.get("invisible") or "False", {}, raw) for node in around)
        return "" if hidden or not all(eval(node.get("t-if") or "True", {"record": record}) for node in around) else shown(line, cell.get("name"))

    rows = [[said(line, cell) for cell in cells] for line in lines]
    there = [at for at in range(len(cells)) if any(row[at] for row in rows)]
    return {"columns": [texts[cells[at].get("name")]["string"] for at in there], "lines": [[row[at] for at in there] for row in rows]}


def of_list(listed, lines, above):
    """ The list of a tab, without the columns that are empty. """
    context = {**lines.env.context}
    parent = SimpleNamespace(**{name: value for name, value in above.items() if name != "context"})
    cells = [cell for cell in listed.iterfind("field") if cell.get("widget") not in (*WIDGETS, "handle") and cell.get("optional") != "hide"
             and not eval(cell.get("column_invisible") or "False", {"parent": parent, "context": context})]
    texts = lines.fields_get(attributes=["string"])

    def said(line, cell):
        def so(text):
            text = " ".join(text.split())
            names = {node.id for node in ast.walk(ast.parse(text, mode="eval")) if isinstance(node, ast.Name) and node.id in line._fields}
            return eval(text, {"parent": parent}, {name: line[name].id if line._fields[name].type == "many2one" else line[name] for name in names})

        if so(cell.get("invisible") or "False"):
            return ""
        return shown(line.with_context(**so(cell.get("context") or "{}")), cell.get("name"), cell)

    rows = [[said(line, cell) for cell in cells] for line in lines]
    there = [at for at in range(len(cells)) if any(row[at] for row in rows)]
    return {"columns": [cells[at].get("string") or texts[cells[at].get("name")]["string"] for at in there], "lines": [[row[at] for at in there] for row in rows]}


def card(record, view):
    """ All that the form of a payment or a contact says and that is not empty: its head
    and its tabs, the lists in them, and its buttons. """
    form = Form(record, view)
    tree, values = form._view["tree"], form._get_eval_context()
    hides = lambda node: eval(" ".join((node.get("invisible") or "False").split()), {"true": True, "false": False}, values)
    names = record.fields_get(attributes=["string"])
    lists = []

    def fields(node, labels):
        found = []
        for child in node:
            if not isinstance(child.tag, str) or child.tag in ("button", "widget", "notebook", "header") or child.get("name") == "button_box" or hides(child):
                continue
            name = child.get("name")
            if child.tag == "label":
                labels[child.get("for")] = child.get("string")
            elif child.tag != "field":
                found += fields(child, labels)
            elif child.get("widget") in WIDGETS or record._fields[name].type.startswith("properties"):
                continue
            elif (cards := child.find("kanban")) is not None:
                lists.append(of_cards(cards, record[name]))
            elif child.get("widget") in (None, "one2many") and (listed := child.find("list")) is not None:
                lists.append(of_list(listed, record[name], values))
            elif text := of_form(form, name, child):
                # What only says something beside another field has no name there.
                beside = name not in labels and node.tag in ("div", "span") and record._fields[name].readonly
                found.append([child.get("string") or labels.get(name) or ("" if beside else names[name]["string"]), str(text)])
        return found

    parts = [[record.name or "", fields(tree.find(".//sheet"), {})]]
    for page in tree.iterfind(".//notebook/page"):
        # A record of a relation has a form with tabs as well.
        if not any(up.tag == "field" for up in page.iterancestors()) and not hides(page):
            before = len(lists)
            parts.append([page.get("string"), fields(page, {})])
            for of in lists[before:]:
                of["caption"] = page.get("string")
    buttons = [[node.get("name"), node.get("string")] for node in tree.iterfind(".//header//button") if node.get("type") == "object" and not any(hides(up) for up in (node, *node.iterancestors()))]
    return {"parts": [part for part in parts if part[1]], "lists": [of for of in lists if of["lines"]], "buttons": buttons}


def clicked(env, lists):
    """ What the search of the client makes of clicks, and what is found after each. """
    language = env["res.lang"]._lang_get(env.lang)
    parameters = language.read(["name", "code", "direction", "date_format", "time_format", "grouping", "decimal_point", "thousands_sep", "week_start"])[0]
    messages = [dict(message) for message in code_translations.get_web_translations("web", env.lang)["messages"]]
    translations = {"hash": "x", "lang_parameters": {**parameters, "week_start": int(parameters["week_start"])}, "modules": {"web": {"messages": messages}}, "multi_lang": True}
    session = {"user": {"lang": env.lang, "tz": env.context["tz"], "uid": env.uid}, "translations": translations, "given": [of["search_view"] for of in lists]}
    # Odoo limits its own memory, which a browser would not get by with.
    client = subprocess.run(["sh", "-c", 'ulimit -Sv unlimited && exec node "$@"', "node", f"{os.environ['ORACLE']}/client.cjs", os.getcwd(), f"{os.environ['ORACLE']}/menus_client.mjs"], input=json.dumps([session], default=str), capture_output=True, text=True, check=False)
    assert client.returncode == 0, client.stderr
    for of, ways in zip(lists, json.loads(client.stdout)[0]):
        searched = of.pop("search_view")
        moves = env[searched["model"]].with_context(**searched["context"])
        for way in ways:
            for step in way["steps"]:
                step["found"] = moves.search(Domain(step.pop("domain")), limit=LINES).ids
        of["ways"] = ways


def of(user, company):
    env = user.env(user=user, context={"lang": user.lang, "tz": user.tz, "allowed_company_ids": [company]})
    visible, lists = env["ir.ui.menu"]._visible_menu_ids(), []

    def walk(menu):
        action = menu.sudo().action
        if action and action._name == "ir.actions.act_window" and action.res_model in (MOVE, *OTHERS) and "list" in action.view_mode:
            context = ast.literal_eval(action.context or "{}")
            model = action.res_model
            moves = env[model].with_context(**context)
            view = next((line.view_id.id for line in action.view_ids if line.view_mode == "list"), action.view_id.id)
            views = moves.get_views([(view, "list"), (action.search_view_id.id, "search")])
            names = views["models"][model]["fields"]
            listed = etree.fromstring(views["views"]["list"]["arch"])
            columns = [node for node in listed.iterfind("field")
                       if node.get("widget") not in WIDGETS and node.get("optional") != "hide" and not eval(node.get("column_invisible") or "False", {"context": context})]
            arch, filters, groups = etree.fromstring(views["views"]["search"]["arch"]), {}, [[]]
            named = collections.Counter()
            for node in arch:
                if node.tag == "separator":
                    groups.append([])
                elif node.tag == "filter" and node.get("date"):
                    named[node.get("name")] += 1
                elif node.tag == "filter" and "group_by" not in (node.get("context") or "") and not eval(node.get("invisible") or "False", {"context": context}):
                    # Two can have one name.
                    named[node.get("name")] += 1
                    name = node.get("name") + f"-{named[node.get('name')]}" * (named[node.get("name")] > 1)
                    groups[-1].append(name)
                    filters[name] = [node.get("string") or node.get("help"), eval(node.get("domain"), {"uid": user.id})]

            def domain(chosen, text=""):
                parts = [Domain(ast.literal_eval(action.domain or "[]"))]
                parts += [Domain.OR([filters[name][1] for name in group if name in chosen]) for group in groups if set(group) & set(chosen)]
                if text:
                    parts.append(Domain(eval(arch.find("field[@filter_domain]").get("filter_domain"), {"self": text})))
                return Domain.AND(parts)

            begins = [name for name in filters if context.get(f"search_default_{name}")]
            found = moves.search(domain(begins), limit=2 * LINES)
            names_of = list(filters)
            narrowed = [([], ""), *(([name], "") for name in names_of), *(([names_of[at - 1], name], "") for at, name in enumerate(names_of)), ([names_of[0], names_of[-1]], "")]
            some = found[:1]
            partner = some.partner_id if "partner_id" in some._fields else some
            texts = {str(partner.name or "")[:4], str(some.name or "")[-5:], str("ref" in some._fields and some.ref or "none"), "%", "a_b", "O'x \\ \"&=#", "zz zz"} - {""}
            narrowed += [(begins, text) for text in sorted(texts)] + [([], sorted(texts)[-1])]
            if model == MOVE:
                opened = [[move.id, tabs(move), move.has_access("write")] for move in found[:OPENED] | found.filtered("invoice_payments_widget")[:OPENED]]
            else:
                form = next((line.view_id.id for line in action.view_ids if line.view_mode == "form"), False)
                several = moves.search(domain([]), limit=200).grouped({"account.payment": "state", "product.template": "type"}.get(model) or (lambda one: (one.is_company, bool(one.child_ids), "bank_ids" in one._fields and one.has_access("write")))).values()
                # Without what the list sets for new ones.
                plain = {key: value for key, value in moves.env.context.items() if not key.startswith("search_default_")}
                opened = [[one.id, card(one.with_context(plain), form), one.has_access("write")] for one in found[:OPENED] | moves.union(*(some[:3] for some in several))]
            lists.append({
                "model": model, "name": menu.get_external_id()[menu.id], "caption": menu.name, "section": menu.parent_id.name,
                "makes": listed.get("create", "true").lower() not in ("0", "false"),
                "columns": [node.get("string") or names[node.get("name")]["string"] for node in columns],
                "search": arch.find("field[@filter_domain]").get("string") or names[arch.find("field[@filter_domain]").get("name")]["string"],
                "filters": [[name, filters[name][0], name in begins] for name in filters],
                "narrowed": [[chosen, text, moves.search(domain(chosen, text), limit=LINES).ids] for chosen, text in narrowed],
                "opened": opened,
                "search_view": {"model": model, "arch": views["views"]["search"]["arch"], "fields": names, "context": {**context}, "domain": ast.literal_eval(action.domain or "[]")},
                "lines": [[move.id, *(shown(move, node.get("name"), node) for node in columns)] for move in found],
            })
        for child in env["ir.ui.menu"].search([("parent_id", "=", menu.id)]):
            if child.id in visible:
                walk(child)

    walk(env.ref("account.menu_finance"))
    clicked(env, lists)
    return lists


company = env[MOVE].search([], limit=1).company_id
languages = [code for code, _ in env["res.lang"].get_installed()]
# What Odoo's source says in them, which a language that was only switched on has not got.
env["ir.module.module"].search([("state", "=", "installed")])._update_translations(languages, True)
# Lines of every kind, in a move that is the first of its list.
some = env[MOVE].search([("move_type", "=", "out_invoice"), ("company_id", "=", company.id), ("invoice_line_ids.tax_ids", "!=", False)], limit=1)
product = env["product.product"].create({"name": "Regal", "default_code": "R 1"})
for kind in ("out_invoice", "in_invoice"):
    account = env["account.account"].search([("company_ids", "parent_of", company.ids), ("account_type", "=", "income" if kind == "out_invoice" else "expense")], limit=1)

    def line(name, **values):
        return Command.create({"name": name, **values, **({} if "display_type" in values else {"account_id": account.id})})

    tax = env["account.tax"].search([("company_id", "=", company.id), ("type_tax_use", "=", "sale" if kind == "out_invoice" else "purchase")], limit=2)
    env[MOVE].create({
        "move_type": kind, "partner_id": some.partner_id.id, "invoice_date": "2099-01-01", "company_id": company.id,
        "invoice_line_ids": [
            line("vor allem", price_unit=1234.5678, quantity=2),
            line("Montage", display_type="line_section"),
            line(False, product_id=product.id, price_unit=10, quantity=1.25, tax_ids=[Command.set(tax.ids)]),
            line("erster Teil <b>", display_type="line_subsection"),
            line("Anfahrt\nund zurück", price_unit=0.123456, quantity=1000, tax_ids=[Command.clear()]),
            line("bitte klingeln", display_type="line_note"),
            line("zweiter Teil", display_type="line_subsection"),
            line("Nachlass", price_unit=-5.5, quantity=1),
            line("genau die Hälfte", price_unit=1.0078125, quantity=1),
            line("mehr Stellen als eine Zahl hat", price_unit=100000000.123456, quantity=1),
            line("Material", display_type="line_section"),
            line(False, product_id=product.id, price_unit=99999.999999, quantity=3),
        ],
    })

# Moves and payments on the first and the last days of months, as far back as a filter by
# a period goes and one day more. Payments of one day are in the order of their names.
now = fields.Date.today()
edges = {date_utils.start_of(now, "month") - relativedelta(months=back) for back in (0, 1, 2, 3)}
edges |= {now.replace(year=now.year - back, month=month, day=1) for back in (0, 1, 2) for month in (1, 4, 10)}
for day in sorted(edges | {day - relativedelta(days=1) for day in edges}):
    for kind in ("out_invoice", "in_invoice"):
        env[MOVE].create({"move_type": kind, "partner_id": some.partner_id.id, "invoice_date": day, "date": day, "invoice_date_due": day, "company_id": company.id, "invoice_line_ids": [Command.create({"name": "am Rand", "price_unit": 1, "tax_ids": [Command.clear()]})]})
    for way in ("inbound", "outbound"):
        env["account.payment"].create({"name": f"{way} {day}", "payment_type": way, "partner_type": "customer" if way == "inbound" else "supplier", "partner_id": some.partner_id.id, "amount": 1, "date": day, "company_id": company.id})

# Contacts of which much is known, whose names come first. What they may owe is asked.
company.account_use_credit_limit = True
places = {"street": "Am Markt 1", "street2": "Hof", "zip": "14467", "city": "Potsdam", "state_id": env["res.country.state"].search([("country_id", "=", env.ref("base.de").id)], limit=1).id, "country_id": env.ref("base.de").id}
tags = env["res.partner.category"].create([{"name": "Bau"}, {"name": "Stamm <b>"}])
firm = env["res.partner"].create({
    "name": "1. Regalbau & Söhne", "is_company": True, **places, "vat": "DE136695976", "phone": "+49 331 1234", "email": "post@example.com", "website": "https://example.com",
    "lang": languages[0], "category_id": [Command.set(tags.ids)], "user_id": env.user.id, "ref": "K 17", "comment": "<p>erst</p><ul><li>eins</li><li>zwei</li></ul>",
    "property_payment_term_id": env["account.payment.term"].search([], limit=1).id, "use_partner_credit_limit": True, "credit_limit": 1234.5, "customer_rank": 1, "supplier_rank": 1,
    "bank_ids": [Command.create({"acc_number": "DE89 3704 0044 0532 0130 00"}), Command.create({"acc_number": "4711", "acc_holder_name": "Sohn"})],
    "child_ids": [Command.create({"name": "Zoe", "function": "Leitung", "email": "zoe@example.com"}), Command.create({"name": "Lager", "type": "delivery", **places}), Command.create({"type": "invoice", "city": "Berlin"})],
})
firm.child_ids.write({"customer_rank": 1, "supplier_rank": 1})
env["res.partner"].create({"name": "1. wer allein ist", "company_name": "Ohne Firma", "function": "Meister", "customer_rank": 1, "supplier_rank": 1})

# Products of every kind.
colours = env["product.attribute"].create({"name": "Farbe", "value_ids": [Command.create({"name": name}) for name in ("rot", "blau")]})
plain_ones = env["product.template"].create([
    {"name": "1. Regal", "default_code": "R 17", "barcode": "4006381333931", "list_price": 1234.567, "standard_price": 99.994, "type": "consu", "product_tag_ids": [Command.create({"name": "Neu <b>"})], "description": "<p>nur <b>intern</b></p>", "description_sale": "zwei\nZeilen", "is_favorite": True},
    {"name": "1. Montage", "type": "service", "list_price": 0, "purchase_ok": False, "taxes_id": [Command.clear()]},
    {"name": "1. Tisch", "list_price": 10, "sale_ok": False, "attribute_line_ids": [Command.create({"attribute_id": colours.id, "value_ids": [Command.set(colours.value_ids.ids)]})]},
])
env["product.template"].create({"name": "1. Paket", "type": "combo", "purchase_ok": False, "combo_ids": [Command.create({"name": "Wahl", "combo_item_ids": [Command.create({"product_id": plain_ones[0].product_variant_id.id})]})]})
prices = env["product.pricelist"].create({"name": "Händler", "currency_id": company.currency_id.id, "item_ids": [
    Command.create({"applied_on": "1_product", "product_tmpl_id": plain_ones[0].id, "compute_price": "fixed", "fixed_price": 1000, "min_quantity": 2}),
    Command.create({"applied_on": "1_product", "product_tmpl_id": plain_ones[0].id, "compute_price": "percentage", "percent_price": 12.5}),
    Command.create({"applied_on": "0_product_variant", "product_tmpl_id": plain_ones[2].id, "product_id": plain_ones[2].product_variant_ids[0].id, "compute_price": "formula", "base": "list_price", "price_discount": 5, "price_surcharge": 1}),
]})
plain_ones[0].write({"weight": 12.5, "volume": 0.25})

users = []
for number_of, groups in enumerate([["group_account_invoice"], ["group_account_manager"], ["group_account_readonly"], ["group_account_user"], ["group_account_readonly", "base.group_multi_company", "product.group_product_variant", "product.group_product_pricelist", "uom.group_uom"]]):
    groups = [env.ref(group if "." in group else f"account.{group}").id for group in ["base.group_user", *groups]]
    users.append(env["res.users"].create({
        "name": f"menus {number_of}", "login": f"menus_{number_of}", "company_id": company.id, "company_ids": [Command.set(company.ids)],
        "group_ids": [Command.set(groups)], "lang": languages[number_of % len(languages)],
    }))
env.cr.commit()
for user in users:
    env.invalidate_all()
    print("MENUS", json.dumps({"user": user.id, "company": company.id, "language": user.lang, "lists": of(user, company.id)}, ensure_ascii=False))
