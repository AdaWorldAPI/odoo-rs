# Writes the windows that somebody fills in, of a payment, of a credit note and of an
# invoice that is sent: when
# each shows what, as Python for ruff to compile, and what it says in every language
# as a table.
#
# Run through `odoo-bin shell` on a database with nothing but `account` and what it
# installs. BUTTONS_OUT is the directory. All languages are loaded for that, which
# nothing here commits. An entry is either what is said, as parts, or a field. Its
# numbers are those of the conditions: one that hides it, one that keeps it from being
# changed and one that lets nobody leave it out. The caption of a field is the
# field's own where the view has none. The title is that of the action that opens it.
import ast
import collections
import json
import os

# Each with its view, and with the method that says when it shows what.
WINDOWS = {
    "account.payment.register": ("account.view_account_payment_register_form", "_payment_window"),
    "account.move.reversal": ("account.view_account_move_reversal", "_reversal_window"),
    "account.move.send.wizard": ("account.account_move_send_wizard_form", "_sending_window"),
}
languages = env["res.lang"].with_context(active_test=False).search([])
languages.active = True
languages = sorted(languages.mapped("code"))
addons = env["ir.module.module"].search([("state", "=", "installed")])
addons._update_translations(languages, True)
env.flush_all()
env.invalidate_all()


class OfRecord(ast.NodeTransformer):
    """ The names of a condition are fields of the record. The client finds nothing in
    one with JSON that has nothing, which Python does not take for a list. """
    def visit_Name(self, node):
        field = env[MODEL]._fields[node.id]
        return ast.parse(f"(wizard.{field.name} or [])" if field.type == "json" else f"wizard.{field.name}", mode="eval").body


def number(tests):
    """ The number of the condition that one of these holds, or None if none can. """
    tests = [" ".join(test.split()) for test in tests if test]
    tests = [test for test in dict.fromkeys(tests) if test not in ("0", "False")]
    if not tests:
        return None
    if {"1", "True"} & set(tests):
        return True
    test = " or ".join(f"({test})" for test in tests)
    return conditions.setdefault(ast.unparse(OfRecord().visit(ast.parse(test, mode="eval"))), len(conditions))


def plain(said):
    # As HTML shows it.
    return " ".join((said or "").split())


def parts(node):
    """ What is said in a node, in order. """
    found = []

    def text(said):
        if plain(said):
            found.append(["text", plain(said)])

    text(node.text)
    for child in node:
        assert not child.get("invisible"), child.tag
        if child.tag == "field":
            found.append(["value", child.get("name")])
        else:
            assert child.tag in ("p", "b", "span", "button"), child.tag
            found.extend(parts(child))
        text(child.tail)
    return found


def entries(node, hidden, caption):
    """ The entries of a node. `caption` has the label that stands before a field. """
    found = []
    for child in node:
        if child.tag == "footer" or not isinstance(child.tag, str):
            continue
        within = [*hidden, child.get("invisible")]
        if number(within) is True:
            continue
        assert not child.get("groups") or child.get("groups") == "base.group_multi_currency", child.get("groups")
        name = child.get("name")
        if child.tag == "label":
            caption[child.get("for")] = child.get("string")
        elif child.tag == "field":
            string = child.get("string") or caption.pop(name, None)
            found.append(["field", number(within), name, string, number([child.get("readonly")]), env[MODEL]._fields[name].required or number([child.get("required")]), child.get("groups")])
        elif child.get("role") == "alert" and child[0].tag != "field":
            found.append(["said", number(within), parts(child)])
        else:
            assert child.tag in ("group", "div"), child.tag
            found.extend(entries(child, within, caption))
    return found


def said(form):
    """ The entries of the window and its buttons. """
    [footer] = form.iterfind("footer")
    does = [[number([b.get("invisible")]), b.get("name"), b.get("string")] for b in footer if b.get("type") == "object"]
    [cancel] = [b.get("string") for b in footer if b.get("special") == "cancel"]
    fields = [node.get("name") for node in form.iter("field")]
    # Odoo adds those that only a condition has.
    tests = [node.get(of) for node in form.iter() for of in ("invisible", "readonly", "required") if node.get(of)]
    for test in tests:
        fields += [n.id for n in ast.walk(ast.parse(" ".join(test.split()), mode="eval")) if isinstance(n, ast.Name)]
    # And those that only says what a relation offers.
    for name in dict.fromkeys(fields):
        domain = env[MODEL]._fields[name].get_description(env, ["domain"]).get("domain")
        if isinstance(domain, str):
            fields += [n.id for n in ast.walk(ast.parse(domain.strip(), mode="eval")) if isinstance(n, ast.Name) and n.id in env[MODEL]._fields]
    fields = list(dict.fromkeys(fields))
    # What the client sends of what nobody can change.
    kept = sorted({node.get("name") for node in form.iter("field") if node.get("force_save") == "1"})
    return [fields, kept], [entries(form, [], {}), does, cancel]


out = os.environ["BUTTONS_OUT"]
for MODEL, (view, method) in WINDOWS.items():
    conditions, by_language = {}, {}
    for language in languages:
        fields, by_language[language] = said(env.ref(view).with_context(lang=language)._get_combined_arch())
    rows = collections.defaultdict(list)
    for language, window in by_language.items():
        rows[json.dumps(window, ensure_ascii=False)].append(language)
    name = MODEL.replace(".", "_")
    with open(f"{out}/{name}.py", "w") as f:
        f.write(f"# When the window of {MODEL} shows what, as Odoo 19.0 at {os.environ['ODOO_REVISION']} has it. By scripts/oracle/export_windows.py.\n")
        f.write(f"from odoo import models\n\n\nclass IrUiView(models.Model):\n    _inherit = 'ir.ui.view'\n\n    def {method}(self, wizard):\n        return [\n")
        for condition in conditions:
            f.write(f"            bool({condition}),\n")
        f.write("        ]\n")
    with open(f"{out}/{name}.tsv", "w") as f:
        f.write(f"# What the window of {MODEL} says: its entries and its buttons. A number is that of the condition in {name}.py. By scripts/oracle/export_windows.py.\nlanguages\twindow\n")
        f.write(f"*\t{json.dumps(fields)}\n")
        f.writelines(f"{','.join(of)}\t{window}\n" for window, of in sorted(rows.items(), key=lambda row: row[1]))
    print("WINDOW", MODEL, len(conditions), "LANGUAGES", len(rows))
