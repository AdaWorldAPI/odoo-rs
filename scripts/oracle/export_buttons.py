# Writes the buttons of a form that call a method, with when Odoo shows each, as
# Python for ruff to compile, and their captions in every language as a table.
#
# Run through `odoo-bin shell`. BUTTONS_OUT is the directory. The conditions are
# those of the view with what the installed addons make of it. The web client
# evaluates them, on the fields of the record, with Python's syntax.
import ast
import collections
import json
import os

from odoo.tools.translate import get_po_paths, translation_file_reader

MODEL = "account.move"
form = env.ref("account.view_move_form")
buttons = []
for button in form._get_combined_arch().iterfind(".//header//button[@type='object']"):
    # What is around it could hide it too.
    assert not any(up.get("invisible") or up.get("groups") for up in button.iterancestors() if up.tag != "form"), button.get("name")
    assert not button.get("column_invisible"), button.get("name")
    buttons.append((button.get("name"), button.get("string"), button.get("invisible") or "False", button.get("groups") or "", button.get("context") or "{}", button.get("confirm") or ""))


class OfRecord(ast.NodeTransformer):
    """ The names of a condition are fields of the record. One that another addon
    adds comes with what that makes of the view, and is not there without it. """
    def visit_Name(self, node):
        field = env[MODEL]._fields[node.id]
        of_record = f"move.{field.name}"
        if field._module != "account" and field.name not in env["base"]._fields:
            of_record = f"({field.name!r} in move._fields and {of_record})"
        return ast.parse(of_record, mode="eval").body


lines = [
    f"# The buttons of the form of {MODEL}, as Odoo 19.0 at {os.environ['ODOO_REVISION']} shows them. By scripts/oracle/export_buttons.py.\n",
    "from odoo import models\n\n\n", "class IrUiView(models.Model):\n", "    _inherit = 'ir.ui.view'\n\n",
    "    def _move_buttons(self, move):\n", "        has_groups = self.env.user.has_groups\n", "        shown = []\n",
]
for name, caption, invisible, groups, context, confirm in buttons:
    unless = ast.unparse(OfRecord().visit(ast.parse(" ".join(invisible.split()), mode="eval")))
    of_groups = f"has_groups({groups!r}) and " if groups else ""
    lines += [f"        if {of_groups}not ({unless}):\n", f"            shown.append(({name!r}, {caption!r}, {ast.literal_eval(context)!r}, {confirm!r}))\n"]
out = os.environ["BUTTONS_OUT"]
open(f"{out}/account_move_buttons.py", "w").write("".join(lines) + "        return shown\n")

# The captions as the addons of the view translate them.
captions = {text for button in buttons for text in (button[1], button[-1]) if text}
views = set((form | form._get_inheriting_views()).get_external_id().values()) - {""}
rows = collections.defaultdict(list)
for language in sorted(env["res.lang"].with_context(active_test=False).search([]).mapped("code")):
    said = {}
    for addon in sorted({view.partition(".")[0] for view in views}):
        for path in get_po_paths(addon, language):
            with open(path, "rb") as f:
                for row in translation_file_reader(f):
                    if row["type"] == "model_terms" and f"{row['module']}.{row['imd_name']}" in views and row["src"] in captions and row["value"]:
                        said[row["src"]] = row["value"]
    for caption, translation in said.items():
        if translation != caption:
            rows[caption, translation].append(language)
with open(f"{out}/account_move_buttons.tsv", "w") as f:
    f.write("# The captions of the buttons in other languages. By scripts/oracle/export_buttons.py.\nview\tterm\tlanguages\ttranslation\n")
    for (caption, translation), of in sorted(rows.items()):
        caption, translation = (json.dumps(t, ensure_ascii=False) for t in (caption, translation))
        f.write(f"account.view_move_form\t{caption}\t{','.join(of)}\t{translation}\n")
print("BUTTONS", len(buttons), "CAPTIONS", len(rows), json.dumps(sorted(captions)))
