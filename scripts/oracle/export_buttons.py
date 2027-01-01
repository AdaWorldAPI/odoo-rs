# Writes the buttons of a form that call a method, with when Odoo shows each, and the
# lists of lines in its tabs, with the columns that nobody has to ask for, as Python for
# ruff to compile, and their captions in every language as a table.
#
# Run through `odoo-bin shell`. BUTTONS_OUT is the directory. The conditions are
# those of the view with what the installed addons make of it. The web client
# evaluates them, on the fields of the record, with Python's syntax.
import ast
import collections
import json
import os

from odoo.tools.translate import code_translations, get_po_paths, translation_file_reader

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
    adds comes with what that makes of the view, and is not there without it. For a line
    the record is its `parent`. """
    def visit_Attribute(self, node):
        assert isinstance(node.value, ast.Name) and node.value.id == "parent", ast.unparse(node)
        return self.visit_Name(ast.Name(node.attr))

    def visit_Name(self, node):
        field = env[MODEL]._fields[node.id]
        of_record = f"move.{field.name}"
        if field._module != "account" and field.name not in env["base"]._fields:
            of_record = f"({field.name!r} in move._fields and {of_record})"
        return ast.parse(of_record, mode="eval").body


def of_record(condition):
    return ast.unparse(OfRecord().visit(ast.parse(" ".join(condition.split()), mode="eval")))


lines = [
    f"# The buttons of the form of {MODEL}, as Odoo 19.0 at {os.environ['ODOO_REVISION']} shows them. By scripts/oracle/export_buttons.py.\n",
    "from odoo import models\n\n\n", "class IrUiView(models.Model):\n", "    _inherit = 'ir.ui.view'\n\n",
    "    def _move_buttons(self, move):\n", "        has_groups = self.env.user.has_groups\n", "        shown = []\n",
]
for name, caption, invisible, groups, context, confirm in buttons:
    unless = of_record(invisible)
    of_groups = f"has_groups({groups!r}) and " if groups else ""
    lines += [f"        if {of_groups}not ({unless}):\n", f"            shown.append(({name!r}, {caption!r}, {ast.literal_eval(context)!r}, {confirm!r}))\n"]
out = os.environ["BUTTONS_OUT"]
open(f"{out}/account_move_buttons.py", "w").write("".join(lines) + "        return shown\n")

# What product_label_section_and_note_field_o2m.js makes of `optional="conditional"`.
BILLS, INVOICES = ("in_invoice", "in_refund", "in_receipt"), ("out_invoice", "out_refund", "out_receipt")


def conditional(name):
    hidden = f"move_type in {INVOICES} and not is_sale_installed"
    return f"(move_type in {BILLS} or {hidden})" if name == "product_id" else f"({hidden})"


def hidden_for(condition):
    """ The kinds of a line for which its cell is empty. """
    if not condition:
        return ()
    test = ast.parse(condition, mode="eval").body
    assert isinstance(test.left, ast.Name) and test.left.id == "display_type" and isinstance(test.ops[0], ast.In), condition
    return ast.literal_eval(test.comparators[0])


def when(indent, groups, hidden, does):
    """ What is done where somebody sees it. """
    parts = [f"has_groups({groups!r})"] if groups else []
    unless = " or ".join(f"({one})" for one in hidden if one)
    parts += [f"not ({of_record(unless)})"] if unless else []
    if not parts:
        return [indent + line for line in does]
    return [f"{indent}if {' and '.join(parts)}:\n", *(f"{indent}    {line}" for line in does)]


tabs = [
    f"# The lists of lines in the form of {MODEL}, as Odoo 19.0 at {os.environ['ODOO_REVISION']} shows them. By scripts/oracle/export_buttons.py.\n",
    "from odoo import models\n\n\n", "class IrUiView(models.Model):\n", "    _inherit = 'ir.ui.view'\n\n",
    "    def _move_lines(self, move):\n", "        has_groups = self.env.user.has_groups\n", "        shown = []\n",
]
of_tabs = set()
arch = form._get_combined_arch()
form._postprocess_debug_to_cache(arch)
for name in ("invoice_line_ids", "line_ids"):
    page = arch.find(f".//notebook/page/field[@name='{name}']/..")
    field = page.find(f"field[@name='{name}']")
    view = field.find("list")
    # In this order, which is not that of the model.
    assert view.get("default_order") == "sequence, id"
    does = ["columns = []\n"]
    of_tabs.add(page.get("string"))
    for column in view.iterfind("field"):
        hidden, optional = " ".join((column.get("column_invisible") or "").split()), column.get("optional")
        if hidden == "True" or optional == "hide" or column.get("widget") in ("handle", "analytic_distribution") or column.get("__debug__") == "True":
            continue
        assert optional in (None, "show", "conditional"), optional
        if column.get("string"):
            of_tabs.add(column.get("string"))
        said = (column.get("name"), column.get("string") or "", hidden_for(column.get("invisible")), bool(column.get("sum")))
        unless = conditional(column.get("name")) if optional == "conditional" else ""
        does += when("", column.get("groups"), [hidden, unless], [f"columns.append({said!r})\n"])
    added = tuple(filter(None, field.get("aggregated_fields", "").split(",")))
    # Below its lines a tab can have what they come to, and what of that is paid.
    group = page.find(".//field[@name='tax_totals']/..")
    totals = "False"
    if group is not None:
        assert [node.get("name") for node in group] == ["tax_totals", "invoice_payments_widget", "amount_residual"] and not group.get("groups")
        assert [node.get("invisible") for node in group] == [None, "not invoice_payments_widget", None]
        totals = f"not ({of_record(group.get('invisible'))})"
    does.append(f"shown.append(({page.get('string')!r}, move.{name}.sorted(lambda line: (line.sequence, line.id)), columns, {added!r}, {totals}))\n")
    tabs += when("        ", page.get("groups"), [page.get("invisible"), field.get("invisible")], does)
open(f"{out}/account_move_lines.py", "w").write("".join(tabs) + "        return shown\n")

exec(open(os.path.join(os.environ["ORACLE"], "export_form.py")).read())

# The captions as the addons of the view translate them.
captions = of_tabs | captions_of_form | {text for button in buttons for text in (button[1], button[-1]) if text}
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
            rows["account.view_move_form", caption, translation].append(language)
    # What the templates of the client say: account_payment.xml and tax_totals.xml.
    said = {message["id"]: message["string"] for message in code_translations.get_web_translations("account", language)["messages"]}
    for caption in ("Total", "Rounding", "Paid on", "Reversed on", "Exchange Difference"):
        if said.get(caption, caption) != caption:
            rows["web:account", caption, said[caption]].append(language)
with open(f"{out}/account_move_buttons.tsv", "w") as f:
    f.write("# The captions of the buttons, tabs and columns in other languages. By scripts/oracle/export_buttons.py.\nview\tterm\tlanguages\ttranslation\n")
    for (view, caption, translation), of in sorted(rows.items()):
        caption, translation = (json.dumps(t, ensure_ascii=False) for t in (caption, translation))
        f.write(f"{view}\t{caption}\t{','.join(of)}\t{translation}\n")
print("BUTTONS", len(buttons), "CAPTIONS", len(rows), json.dumps(sorted(captions)))
