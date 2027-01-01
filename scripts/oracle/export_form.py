# Writes the form of a move as somebody fills it in: which fields Odoo's client holds,
# what of them may be changed when, and how they stand on the page. `exec`uted by
# export_buttons.py, whose names it uses, in a transaction that is taken back.
#
# The conditions, domains and contexts of the view are compiled like Odoo's code. The
# client evaluates them on the values that it holds, so here `move` and `line` are
# dicts of those and not records.
from odoo.tests.form import Form

LINE = "account.move.line"
# What the client shows with a widget of its own, which is no field to fill in: what the
# buttons open, warnings, the payments of an invoice and what its lines come to.
WIDGETS = ("statinfo", "statusbar", "actionable_errors", "x2many_buttons", "payment", "account-tax-totals-field", "receipt_selector", "many2many_tags", "handle", "analytic_distribution")


class OfValues(ast.NodeTransformer):
    """ The names of a condition are values of the record, and those of a field that
    another addon adds are there only with it. """
    def __init__(self, model, own):
        self.model, self.own = model, own

    def of(self, model, own, name):
        field = env[model]._fields[name]
        added = field._module != "account" and name not in env["base"]._fields
        return ast.parse(f"{own}.get({name!r})" if added else f"{own}[{name!r}]", mode="eval").body

    def visit_Attribute(self, node):
        if isinstance(node.value, ast.Name) and node.value.id == "parent":
            return self.of(MODEL, "move", node.attr)
        return self.generic_visit(node)

    def visit_Name(self, node):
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


def of_values(text, model, own):
    """ Python as the client reads it, which knows `true` as well. """
    text = " ".join(text.split())
    return ast.unparse(OfValues(model, own).visit(ast.parse(text, mode="eval")))


class Conditions:
    """ The conditions of a view by their number. """
    def __init__(self, model, own):
        self.model, self.own, self.all = model, own, {}

    def number(self, tests):
        """ That of what holds when one of these does, or whether it always or never does. """
        tests = [" ".join(str(test).split()) for test in tests if test]
        test = " or ".join(f"({test})" for test in dict.fromkeys(tests)) or "False"
        test = Folded().visit(ast.parse(test, mode="eval").body)
        if isinstance(test, ast.Constant):
            return bool(test.value) or None
        return self.all.setdefault(of_values(ast.unparse(test), self.model, self.own), len(self.all))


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
        if info.get("edition_view"):
            of["type"], of["back"] = "one2many", info["relation_field"]
        fields.append({k: v for k, v in of.items() if v is not None and v is not False})
    return fields


domains = {}


def domain_of(node, model, own):
    """ The number of the domain of a relation, which is the field's own where the view
    has none. """
    field = env[model]._fields[node.get("name")]
    if not field.relational or field.type == "one2many":
        return None
    domain = node.get("domain") or env[model].fields_get([field.name], ["domain"])[field.name]["domain"]
    domain = domain if isinstance(domain, str) else repr(domain)
    return domains.setdefault((own, of_values(domain, model, own)), len(domains))


def stands(node, conditions, model, own, hidden=(), groups=(), caption=None):
    """ What of a node is a field to be filled in, with what hides it and who sees it. """
    caption = {} if caption is None else caption
    found = []
    for child in node:
        if not isinstance(child.tag, str) or child.tag in ("button", "widget", "notebook", "header"):
            continue
        within = [*hidden, child.get("invisible")]
        needs = [*groups, *filter(None, [child.get("groups")])]
        if conditions.number(within) is True or child.get("__debug__") == "True":
            continue
        name = child.get("name")
        if child.tag == "label":
            # Two labels can stand before one field, of which one is hidden.
            caption.setdefault(child.get("for"), []).append([conditions.number(within), child.get("string")])
        elif child.tag != "field":
            found += stands(child, conditions, model, own, within, needs, caption)
        elif child.get("widget") not in WIDGETS and child.get("readonly") != "True":
            if child.get("string"):
                captions_of_form.add(child.get("string"))
            labels = [[None, child.get("string")]] if child.get("string") else [label for label in caption.pop(name, []) if label[1]]
            captions_of_form.update(text for _, text in labels)
            hint = ast.literal_eval((child.get("options") or "{}").replace("true", "True").replace("false", "False")).get("placeholder_field")
            found.append([name, conditions.number(within), conditions.number([child.get("readonly")]), conditions.number([child.get("required")]), needs, labels, domain_of(child, model, own), hint])
    return found


captions_of_form = set()
# Somebody with all groups gets every field.
env.user.group_ids = [(4, env.ref(name).id) for node in form._get_combined_arch().iter() if isinstance(node.tag, str) for name in (node.get("groups") or "").split(",") if name and not name.startswith("!")]
view = Form(env[MODEL].with_context(default_move_type="out_invoice"), "account.view_move_form")._view
arch = form._get_combined_arch()
form._postprocess_debug_to_cache(arch)
of_move = Conditions(MODEL, "move")
fields = held(view, of_move, by_name(n for n in arch.iter("field") if not any(up.tag == "field" for up in n.iterancestors())))
sheet = arch.find(".//sheet")
head = stands(sheet, of_move, MODEL, "move")
more, lists = [], {}
for page in arch.iterfind(".//notebook/page"):
    if page.get("name") == "other_info":
        captions_of_form.add(page.get("string"))
        more.append([of_move.number([page.get("invisible")]), page.get("string"), stands(page, of_move, MODEL, "move", [page.get("invisible")])])
[narration] = arch.xpath(".//page[@name='invoice_tab']//field[@name='narration']")
notes = ["narration", of_move.number(["move_type == 'entry'"]), None, None, [], [], None, None]
rules = {}
contexts = [("move", name, of_values(text, MODEL, "move")) for name, text in view["contexts"].items()]
for name in ("invoice_line_ids", "line_ids"):
    of_line = Conditions(LINE, "line")
    edition = view["fields"][name]["edition_view"]
    node = arch.find(f".//notebook/page/field[@name='{name}']")
    listed = node.find("list")
    lines = held(edition, of_line, by_name(listed.iterfind("field")))
    columns, aside = [], []
    for column in listed.iterfind("field"):
        hidden = of_line.number([column.get("column_invisible")])
        if hidden is True or column.get("widget") in WIDGETS:
            continue
        if column.get("string"):
            captions_of_form.add(column.get("string"))
        if column.get("optional") == "hide":
            # Odoo's client shows it to who asks for it.
            aside.append(len(columns))
        columns.append([column.get("name"), hidden, of_line.number([column.get("readonly")]), of_line.number([column.get("required")]), [column.get("groups")] if column.get("groups") else [], [[None, column.get("string")]] if column.get("string") else [], domain_of(column, LINE, "line"), list(hidden_for(column.get("invisible")))])
    creates = [[create.get("string"), ast.literal_eval(create.get("context") or "{}").get("default_display_type")] for create in listed.iterfind("control/create")]
    captions_of_form.update(text for text, _ in creates)
    lists[name] = {"fields": lines, "columns": columns, "aside": aside, "creates": creates}
    rules[name] = of_line.all
    contexts += [(name, field, of_values(text, LINE, "line")) for field, text in edition["contexts"].items()]
env.cr.rollback()
env.invalidate_all()


def answers(method, conditions, given):
    return [f"    def {method}(self, {given}):\n", "        return [\n", *(f"            bool({test}),\n" for test in conditions), "        ]\n\n"]


code = [
    f"# What the client evaluates in the form of {MODEL}, as Odoo 19.0 at {os.environ['ODOO_REVISION']} has it. By scripts/oracle/export_form.py.\n",
    "from odoo import models\n\n\n", "class IrUiView(models.Model):\n", "    _inherit = 'ir.ui.view'\n\n",
    *answers("_form_of_move", of_move.all, "move, context"),
    *answers("_form_of_line", rules["invoice_line_ids"], "line, move, context"),
    *answers("_form_of_item", rules["line_ids"], "line, move, context"),
    "    def _form_domain(self, number, line, move, context):\n",
]
for (_, domain), number in domains.items():
    code += [f"        if number == {number}:\n", f"            return {domain}\n"]
code += ["        return []\n\n", "    def _form_context(self, of, name, line, move, context):\n"]
for of, name, context in contexts:
    code += [f"        if of == {of!r} and name == {name!r}:\n", f"            return {context}\n"]
open(f"{out}/account_move_form.py", "w").write("".join(code) + "        return {}\n")
structure = {"fields": fields, "head": [*head, notes], "more": more, "lists": lists}
with open(f"{out}/account_move_form.json", "w") as f:
    json.dump(structure, f, indent=1, ensure_ascii=False)
    f.write("\n")
print("FORM", len(fields), len(head), len(more), {name: (len(of["fields"]), len(of["columns"])) for name, of in lists.items()})
