# Writes the forms of moves, payments, contacts and products as somebody fills them in: which fields Odoo's client holds,
# what of them may be changed when, and how they stand on the page. `exec`uted by
# export_buttons.py, whose names it uses, in a transaction that is taken back.
#
# The conditions, domains and contexts of the view are compiled like Odoo's code. The
# client evaluates them on the values that it holds, so here `move`, `payment`, `partner`
# and `line` are dicts of those and not records.
import re

from odoo.fields import Image
from odoo.tests.form import Form

LINE = "account.move.line"
# What the client shows with a widget of its own, which is no field to fill in: what the
# buttons open, warnings, the payments of an invoice and what its lines come to.
WIDGETS = ("statinfo", "statusbar", "actionable_errors", "x2many_buttons", "payment", "account-tax-totals-field", "receipt_selector", "many2many_tags", "handle", "analytic_distribution")
# Of a form that is only looked at less is left out.
PICTURES = ("image", "contact_image", "x2many_buttons", "statinfo", "boolean_favorite")


def is_unread(field):
    """ What no page shows or asks for: pictures, and the code to pay with that Odoo draws. """
    return isinstance(field, Image) or str(field) == "account.payment.qr_code" or field.type in ("properties", "properties_definition")


# The fields of a form that not everybody gets, by the model.
limited = {}


class OfValues(ast.NodeTransformer):
    """ The names of a condition are values of the record. Those of a field that another
    addon adds are there only with it, and some only for who may see them. """
    def __init__(self, model, own, above):
        self.model, self.own, self.above = model, own, above

    def of(self, model, own, name):
        field = env[model]._fields[name]
        added = field._module != "account" and name not in env["base"]._fields or name in limited.get(model, ())
        return ast.parse(f"{own}.get({name!r})" if added else f"{own}[{name!r}]", mode="eval").body

    def visit_Attribute(self, node):
        if isinstance(node.value, ast.Name) and node.value.id == "parent":
            return self.of(*self.above, node.attr)
        return self.generic_visit(node)

    def visit_Name(self, node):
        if node.id == "allowed_company_ids":
            # The client has it beside the values, as it is in the context.
            return ast.parse("context.get('allowed_company_ids')", mode="eval").body
        return node if node.id == "context" else self.of(self.model, self.own, node.id)


class Folded(ast.NodeTransformer):
    """ Without what is always or never so. """
    def visit_BoolOp(self, node):
        self.generic_visit(node)
        decides = isinstance(node.op, ast.Or)
        kept = []
        for value in node.values:
            if not isinstance(value, ast.Constant):
                kept.append(value)
            elif bool(value.value) == decides:
                return ast.Constant(decides)
        return ast.BoolOp(node.op, kept) if len(kept) > 1 else kept[0] if kept else ast.Constant(not decides)


def of_values(text, model, own, above):
    """ Python as the client reads it, which knows `true` as well. """
    text = " ".join(text.split())
    return ast.unparse(OfValues(model, own, above).visit(ast.parse(text, mode="eval")))


class Conditions:
    """ The conditions of a view by their number. """
    def __init__(self, model, own, above):
        self.of, self.all = (model, own, above), {}

    def number(self, tests):
        """ That of what holds when one of these does, or whether it always or never does. """
        tests = [" ".join(str(test).split()) for test in tests if test]
        test = " or ".join(f"({test})" for test in dict.fromkeys(tests)) or "False"
        test = Folded().visit(ast.parse(test, mode="eval").body)
        if isinstance(test, ast.Constant):
            return bool(test.value) or None
        return self.all.setdefault(of_values(ast.unparse(test), *self.of), len(self.all))


def needs_of(nodes):
    """ Who has the field of these nodes at all: nobody else gets it from Odoo, or None
    for everybody. """
    of = [[n.get("groups") for n in (node, *node.iterancestors()) if n.get("groups")] for node in nodes]
    return of if of and all(needs and not any(need.startswith("!") for need in needs) for needs in of) else None


def by_name(nodes):
    found = {}
    for node in nodes:
        found.setdefault(node.get("name"), []).append(node)
    return found


def held(view, conditions, needs):
    """ The fields that the client holds, and what it does with each. """
    fields = []
    for name, info in view["fields"].items():
        if name != "id" and is_unread(env[conditions.of[0]]._fields[name]):
            continue
        modifiers = view["modifiers"][name]
        nodes = [n for n in view["tree"].iter("field") if n.get("name") == name]
        of = {
            "name": name, "type": info["type"],
            "changes": bool(view["onchange"].get(name)),
            "fixed": conditions.number([modifiers.get("readonly")]),
            "sent": bool(nodes and nodes[0].get("force_save")),
            "hidden": conditions.number([modifiers.get("invisible"), modifiers.get("column_invisible")]),
            "needed": conditions.number([modifiers.get("required")]),
            "groups": needs_of(needs.get(name, [])),
            "context": name in view["contexts"],
        }
        if info.get("edition_view") and "relation_field" in info:
            of["type"], of["back"] = "one2many", info["relation_field"]
        fields.append({k: v for k, v in of.items() if v is not None and v is not False})
    return fields


captions_of_form = set()
# The numbers that a widget shows as amounts: the field of their currency, and whether they
# keep the digits that they have themselves.
money_of_form = {}


def of_company(model, name):
    """ The domain that a field has by itself. Odoo writes the company into some, which is
    the first of those that the client has. """
    said = []
    companies = env["res.company"].search([], limit=2)
    if len(companies) < 2:
        # Of one it is not clear what is its number. This is taken back with the rest.
        companies += env["res.company"].create({"name": "Another one"})
    for company in companies:
        domain = env[model].with_company(company).fields_get([name], ["domain"])[name]["domain"]
        domain = domain if isinstance(domain, str) else repr(domain)
        said.append((domain, re.sub(rf"(?<!\d){company.id}(?!\d)", "allowed_company_ids[0]", domain)))
    (one, of_one), (other, of_other) = said
    assert one == other or of_one == of_other, (one, other)
    return one if one == other else of_one


def domain_of(node, domains, of):
    """ The number of the domain of a relation, which is the field's own where the view
    has none. """
    model, own, _ = of
    field = env[model]._fields[node.get("name")]
    if not field.relational or field.type == "one2many":
        return None
    domain = node.get("domain") or of_company(model, field.name)
    return domains.setdefault((own, of_values(domain, *of)), len(domains))


def stands(node, conditions, domains, all_of_it, hidden=(), groups=(), caption=None):
    """ What of a node is a field to be filled in, with what hides it and who sees it. With
    `all_of_it` also those that are only shown. """
    caption = {} if caption is None else caption
    found = []
    for child in node:
        if not isinstance(child.tag, str) or child.tag in ("button", "widget", "notebook", "header"):
            continue
        # What is around nothing but them has no condition either.
        fields = [env[conditions.of[0]]._fields.get(field.get("name")) for field in child.iter("field")]
        if fields and all(field and is_unread(field) for field in fields):
            continue
        within = [*hidden, child.get("invisible")]
        needs = [*groups, *filter(None, [child.get("groups")])]
        if conditions.number(within) is True or child.get("__debug__") == "True":
            continue
        name, widget = child.get("name"), child.get("widget")
        if child.tag == "label":
            # Two labels can stand before one field, of which one is hidden.
            caption.setdefault(child.get("for"), []).append([conditions.number(within), child.get("string")])
        elif child.tag != "field":
            found += stands(child, conditions, domains, all_of_it, within, needs, caption)
        elif not (widget in PICTURES if all_of_it else widget in WIDGETS or child.get("readonly") == "True") and not is_unread(env[conditions.of[0]]._fields[name]):
            if child.get("string"):
                captions_of_form.add(child.get("string"))
            if widget == "monetary" and env[conditions.of[0]]._fields[name].type != "monetary":
                options = ast.literal_eval(child.get("options") or "{}")
                money_of_form[name] = [options.get("currency_field", "currency_id"), bool(options.get("field_digits"))]
            named = bool(child.get("string") or caption.get(name))
            labels = [[None, child.get("string")]] if child.get("string") else [label for label in caption.pop(name, []) if label[1]]
            captions_of_form.update(text for _, text in labels)
            # What only says something beside another field has no name there.
            if not named and node.tag in ("div", "span") and env[conditions.of[0]]._fields[name].readonly:
                labels = [[None, ""]]
            options = ast.literal_eval((child.get("options") or "{}").replace("true", "True").replace("false", "False"))
            found.append([name, conditions.number(within), conditions.number([child.get("readonly")]), conditions.number([child.get("required")]), needs, labels, domain_of(child, domains, conditions.of), options.get("placeholder_field")])
            # One widget for the two ends of a time.
            if widget == "daterange" and (end := options.get("end_date_field")) and not any(of[0] == end for of in found):
                found.append([end, *found[-1][1:5], [], None, None])
    return found


def answers(method, conditions, given):
    return [f"    def {method}(self, {given}):\n", "        return [\n", *(f"            bool({test}),\n" for test in conditions), "        ]\n\n"]


def of_columns(listed, conditions, domains, left_out):
    """ The columns of a list, and which of them Odoo's client shows only to who asks. """
    columns, aside = [], []
    for column in listed.iterfind("field"):
        hidden = conditions.number([column.get("column_invisible")])
        if hidden is True or column.get("widget") in left_out:
            continue
        if column.get("string"):
            captions_of_form.add(column.get("string"))
        if column.get("optional") == "hide":
            aside.append(len(columns))
        columns.append([column.get("name"), hidden, conditions.number([column.get("readonly")]), conditions.number([column.get("required")]), [column.get("groups")] if column.get("groups") else [], [[None, column.get("string")]] if column.get("string") else [], domain_of(column, domains, conditions.of), list(hidden_for(column.get("invisible")))])
    return columns, aside


def of_cards(kanban, conditions, domains):
    """ The fields of a card as the columns of a list, each once. Last is what leaves it out
    of the card of a line: what hides it or what is around it, and what has to be so. """
    columns = {}
    for field in kanban.iterfind(".//templates//field"):
        name = field.get("name")
        if field.get("widget") in PICTURES:
            continue
        assert name not in columns, name
        around = [node for node in (field, *field.iterancestors()) if kanban in node.iterancestors()]
        needs = [re.sub(r"\brecord\.(\w+)\.raw_value\b", r"\1", node.get("t-if")) for node in around if node.get("t-if")]
        hides = conditions.number([*(node.get("invisible") for node in around), *(f"not ({test})" for test in needs)])
        columns[name] = [name, None, True, None, [], [], domain_of(field, domains, conditions.of), hides]
    return list(columns.values()), []


def of_dialog(dialog, conditions, domains):
    """ The fields of a line as the columns of a list, where the client fills it in with a
    form of its own. What hides one is asked of each line. """
    columns = stands(dialog.find("sheet"), conditions, domains, False)
    for column in columns:
        column[1], column[7] = None, column[1]
    return columns


def write_form(form, own, tabs, lists, suffix="", notes=None, **context):
    """ The form of a model, whose records are `own` in the code. `lists` has the lines of it by
    their field, with the name of the method of their conditions. `tabs` says which tabs are
    taken, or none for all, and then with all that they show. """
    global captions_of_form, money_of_form
    captions_of_form, money_of_form = set(), {}
    model, slug, all_of_it, domains = form.model, form.model.replace(".", "_"), tabs is None, {}
    of_record = (model, own, (model, own))
    view = Form(env[model].with_context(**context), form.get_external_id()[form.id])._view
    arch = form._get_combined_arch()
    form._postprocess_debug_to_cache(arch)
    of_own = Conditions(*of_record)
    needs = by_name(n for n in arch.iter("field") if not any(up.tag == "field" for up in n.iterancestors()))
    limited[model] = {name for name, nodes in needs.items() if needs_of(nodes)}
    fields = held(view, of_own, needs)
    sheet = arch.find(".//sheet")
    for box in sheet.xpath(".//div[@name='button_box']"):
        box.getparent().remove(box)
    head = stands(sheet, of_own, domains, all_of_it)
    # These stand in the order of a country.
    within = {field.get("name") for address in sheet.xpath(".//div[hasclass('o_address_format')]") for field in address.iter("field")} if all_of_it else set()
    more, known = [], {}
    for page in arch.iterfind(".//notebook/page"):
        if all_of_it and page.get("__debug__") != "True" or page.get("name") in (tabs or ()):
            captions_of_form.add(page.get("string"))
            for name in lists if all_of_it else ():
                for node in page.iterfind(f".//field[@name='{name}']"):
                    around = [of.get("groups") for of in (node, *node.iterancestors()) if of.get("groups")]
                    hides = of_own.number([of.get("invisible") for of in (node, *node.iterancestors()) if of in page.iter()])
                    node.getparent().remove(node)
                    known[name] = page.get("string"), node, around, hides
            more.append([of_own.number([page.get("invisible")]), page.get("string"), stands(page, of_own, domains, all_of_it, [page.get("invisible")], [page.get("groups")] if page.get("groups") else [])])
    # The first tab is open, and a list in it stands there anyway.
    first = arch.find(".//notebook/page")
    opens_first = all_of_it and bool(more) and first.get("string") == more[0][1] and bool(more[0][2]) and first.get("string") not in {of[0] for of in known.values()}
    if notes:
        head.append([notes, of_own.number(["move_type == 'entry'"]), None, None, [], [], None, None])
    rules, shown = {}, {}
    contexts = [(own, name, of_values(text, *of_record)) for name, text in view["contexts"].items()]
    for name, method in lists.items():
        line_model = env[model]._fields[name].comodel_name
        of_line = Conditions(line_model, "line", (model, own))
        edition = view["fields"][name]["edition_view"]
        caption, node, around, hides = known.get(name) or (None, arch.find(f".//notebook/page/field[@name='{name}']"), [], None)
        listed = node.find("list")
        kanban = node.find("kanban") if listed is None else None
        lines = held(edition, of_line, by_name(listed.iterfind("field")) if kanban is None else {})
        columns, aside = of_columns(listed, of_line, domains, (*PICTURES, "handle") if all_of_it else WIDGETS) if kanban is None else of_cards(kanban, of_line, domains)
        if kanban is not None:
            there = {line["name"] for line in lines}
            columns = [column for column in columns if column[0] in there]
        # What somebody makes there is made in a form with this title.
        dialog = node.find("form") if kanban is not None else None
        creates = [[dialog.get("string"), None]] if dialog is not None else [[create.get("string"), ast.literal_eval(create.get("context") or "{}").get("default_display_type")] for create in (() if listed is None else listed.iterfind("control/create"))]
        captions_of_form.update(text for text, _ in creates)
        shown[name] = {"model": line_model, "tests": method, "fields": lines, "columns": columns, "aside": aside, "creates": creates}
        opens = ast.literal_eval(of_values(node.get("context") or "{}", *of_record)).get("form_view_ref") if kanban is None and not listed.get("editable") else None
        if opens:
            # A line of this list opens in a form of its own too.
            dialogs_of[form] |= env.ref(opens)
            dialog = env.ref(opens)._get_combined_arch()
            form._postprocess_debug_to_cache(dialog)
        if dialog is not None:
            shown[name]["edits"] = of_dialog(dialog, of_line, domains)
        if caption:
            shown[name]["caption"] = caption
        # Who has it where it stands, and when not.
        shown[name].update({key: value for key, value in (("groups", around), ("hidden", hides)) if value is not None and value != []})
        rules[method] = of_line.all
        contexts += [(name, field, of_values(text, *of_line.of)) for field, text in edition["contexts"].items()]
    tests, domain_method, context_method = f"_form_of_{own}", f"_form_domain{suffix}", f"_form_context{suffix}"
    code = [
        f"# What the client evaluates in the form of {model}, as Odoo 19.0 at {os.environ['ODOO_REVISION']} has it. By scripts/oracle/export_form.py.\n",
        "from odoo import models\n\n\n", "class IrUiView(models.Model):\n", "    _inherit = 'ir.ui.view'\n\n",
        *answers(tests, of_own.all, f"{own}, context"),
    ]
    for method, conditions in rules.items():
        code += answers(method, conditions, f"line, {own}, context")
    code.append(f"    def {domain_method}(self, number, line, {own}, context):\n")
    for (_, domain), number in domains.items():
        code += [f"        if number == {number}:\n", f"            return {domain}\n"]
    code += ["        return []\n\n", f"    def {context_method}(self, of, name, line, {own}, context):\n"]
    for of, name, context in contexts:
        code += [f"        if of == {of!r} and name == {name!r}:\n", f"            return {context}\n"]
    with open(f"{out}/{slug}_form.py", "w") as f:
        f.write("".join(code) + "        return {}\n")
    if all_of_it:
        # What is read only, stands nowhere and decides nothing is not read at all.
        uses = {of[0] for of in [*head, *(of for page in more for of in page[2])]} | set(lists) | set(re.findall(r"'(\w+)'", "".join(code)))
        uses |= {env[model]._fields[name].get_currency_field(env[model]) for name in uses if name in env[model]._fields and env[model]._fields[name].type == "monetary"}
        uses |= {currency for currency, _ in money_of_form.values()}
        for of in [*head, *(of for page in more for of in page[2])]:
            # What it would be is for who fills it in.
            of[7] = None
        fields = [of for of in fields if of["name"] in uses or of.get("fixed") is not True]
        for of in shown.values():
            # That one is computed from the company of the record, whom not everybody may read:
            # then there is no form of a line, with the words that Odoo has for it.
            there = uses | {"id", "fiscal_country_codes"} | {column[0] for column in [*of["columns"], *of.get("edits", ())]}
            of["fields"] = [field for field in of["fields"] if field["name"] in there or field.get("fixed") is not True]
    structure = {
        "model": model, "view": form.get_external_id()[form.id], "own": own, "tests": tests, "domain": domain_method, "context": context_method,
        "fields": fields, "head": head, **({"address": [of[0] for of in head if of[0] in within]} if within else {}), "more": more, **({"opens": True} if opens_first else {}), **({"money": money_of_form} if money_of_form else {}), "lists": shown,
    }
    with open(f"{out}/{slug}_form.json", "w") as f:
        json.dump(structure, f, indent=1, ensure_ascii=False)
        f.write("\n")
    captions_of[form] |= captions_of_form - {None}
    print("FORM", model, len(fields), len(head), len(more), {name: (len(of["fields"]), len(of["columns"])) for name, of in shown.items()})


# Somebody with all groups gets every field.
env.user.group_ids = [(4, env.ref(name).id) for of in (form, payment_form, partner_form, product_form) for node in of._get_combined_arch().iter() if isinstance(node.tag, str) for name in (node.get("groups") or "").split(",") if name and not name.startswith("!")]
write_form(form, "move", ("other_info",), {"invoice_line_ids": "_form_of_line", "line_ids": "_form_of_item"}, notes="narration", default_move_type="out_invoice")
write_form(payment_form, "payment", None, {}, "_of_payment", default_payment_type="inbound", default_partner_type="customer")
write_form(partner_form, "partner", None, {"child_ids": "_form_of_address"}, "_of_partner")
write_form(product_form, "product", None, {"attribute_line_ids": "_form_of_variant", "pricelist_rule_ids": "_form_of_price"}, "_of_product")
env.cr.rollback()
env.invalidate_all()
