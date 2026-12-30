# Writes the window in which Odoo asks before it posts a move: when it shows what,
# as Python for ruff to compile, and what it says in every language as a table.
#
# Run through `odoo-bin shell` on a database with nothing but `account` and what it
# installs. BUTTONS_OUT is the directory. All languages are loaded for that, which
# nothing here commits. A paragraph of the window is what stands in it: a text, names
# of records, or a box to tick with its caption. A condition hides it, or a part.
import ast
import collections
import json
import os

MODEL = "validate.account.move"
view = env.ref("account.validate_account_move_view")
languages = env["res.lang"].with_context(active_test=False).search([])
languages.active = True
languages = sorted(languages.mapped("code"))
env["ir.module.module"].search([("name", "=", "account")])._update_translations(languages, True)
env.flush_all()
env.invalidate_all()
conditions = {}


def shown(node):
    """ The number of the condition that hides a node, or None. """
    unless = " ".join((node.get("invisible") or "False").split())
    assert not node.get("groups") and not node.get("column_invisible"), unless
    return None if unless == "False" else conditions.setdefault(unless, len(conditions))


def parts(node):
    """ What stands in a node, in order. """
    found = []

    def text(said, unless=None):
        # As HTML shows it.
        said = " ".join((said or "").split())
        if said:
            found.append(["text", unless, said])

    text(node.text)
    for child in node:
        unless = shown(child)
        if child.tag == "t":
            assert not len(child)
            text(child.text, unless)
        elif child.tag == "field" and child.get("widget") == "many2many_tags":
            found.append(["names", unless, child.get("name")])
        elif child.tag == "field":
            assert type(env[MODEL]._fields[child.get("name")]).__name__ == "Boolean", child.get("name")
            found.append(["box", unless, child.get("name")])
        else:
            # The caption of the box before it.
            assert child.tag == "label" and found[-1][0] == "box" and found[-1][2] == child.get("for"), child.tag
            found[-1].append(" ".join(child.get("string").split()))
        text(child.tail)
    assert all(len(part) == 4 for part in found if part[0] == "box"), found
    return found


def said(form):
    """ The title of the window, its paragraphs and its buttons. """
    paragraphs = []
    for node in form:
        if node.tag == "footer":
            [confirm, cancel] = [button.get("string") for button in node]
            [does] = [(b.get("name"), ast.literal_eval(b.get("context"))) for b in node if b.get("type") == "object"]
        elif node.tag == "group":
            [inner] = [child for child in node if child.tag == "div"]
            paragraphs.append([shown(node), parts(inner)])
        elif not (node.tag == "field" and node.get("invisible") == "1"):
            assert node.tag == "h4", node.tag
            paragraphs.append([None, parts(node)])
    return does, [form.get("string"), paragraphs, confirm, cancel]


by_language = {}
for language in languages:
    does, by_language[language] = said(view.with_context(lang=language)._get_combined_arch())
rows = collections.defaultdict(list)
for language, window in by_language.items():
    rows[json.dumps(window, ensure_ascii=False)].append(language)


class OfRecord(ast.NodeTransformer):
    def visit_Name(self, node):
        return ast.parse(f"wizard.{env[MODEL]._fields[node.id].name}", mode="eval").body


out = os.environ["BUTTONS_OUT"]
with open(f"{out}/validate_account_move.py", "w") as f:
    f.write(f"# When the window of {MODEL} shows what, as Odoo 19.0 at {os.environ['ODOO_REVISION']} has it. By scripts/oracle/export_question.py.\n")
    f.write("from odoo import models\n\n\nclass IrUiView(models.Model):\n    _inherit = 'ir.ui.view'\n\n    def _question(self, wizard):\n        return [\n")
    for unless in conditions:
        f.write(f"            not ({ast.unparse(OfRecord().visit(ast.parse(unless, mode='eval')))}),\n")
    f.write(f"        ], {does!r}\n")
with open(f"{out}/validate_account_move.tsv", "w") as f:
    f.write(f"# What the window of {MODEL} says: its title, its paragraphs and its buttons. A number is that of the condition in validate_account_move.py. By scripts/oracle/export_question.py.\nlanguages\twindow\n")
    f.writelines(f"{','.join(of)}\t{window}\n" for window, of in sorted(rows.items(), key=lambda row: row[1]))
print("QUESTION", len(conditions), "LANGUAGES", len(rows))
