# Writes harvest/registry/defaults.py: what Odoo writes into a field as its default where that
# is a `lambda` in the field itself, as a method of the model for ruff to compile. One that
# names anything but the record is left out, and od-orm refuses it when it is asked for.
#
# Run through `odoo-bin shell` on a database with `account`; DEFAULTS_OUT is the file, and
# harvest/registry/models.tsv beside it has the models.
import ast
import builtins
import os

out = os.environ["DEFAULTS_OUT"]
with open(os.path.join(os.path.dirname(out), "models.tsv")) as f:
    models = [line.split("\t")[0] for line in f if not line.startswith(("#", "model\t"))]
trees, root = {}, os.path.realpath(".") + "/"


def lambda_of(function):
    """ The source of a default, if it is a `lambda` of the record alone. """
    code = function.__code__
    if code.co_name != "<lambda>" or not os.path.realpath(code.co_filename).startswith(root):
        return None
    if code.co_filename not in trees:
        with open(code.co_filename) as f:
            trees[code.co_filename] = ast.parse(f.read())
    for node in ast.walk(trees[code.co_filename]):
        if isinstance(node, ast.keyword) and node.arg == "default" and isinstance(node.value, ast.Lambda) and node.value.lineno == code.co_firstlineno:
            of = node.value
            named = [name for name in ast.walk(of.body) if isinstance(name, ast.Name)]
            own = {arg.arg for arg in of.args.args} | {name.id for name in named if isinstance(name.ctx, ast.Store)}
            if len(of.args.args) == 1 and all(name.id in own or hasattr(builtins, name.id) for name in named):
                return of.args.args[0].arg, ast.unparse(of.body), f"{os.path.realpath(code.co_filename).removeprefix(root)}:{of.lineno}"
    return None


code = [f"# What is a `lambda` in the fields of Odoo 19.0 at {os.environ['ODOO_REVISION']}, as methods. By scripts/oracle/export_defaults.py.\n", "from odoo import models\n"]
left = []
for model in models:
    found = {}
    for name, field in sorted(env[model]._fields.items()):
        if not field.related and field.default and callable(field.default) and hasattr(field.default, "__code__"):
            of = lambda_of(field.default)
            if of:
                found[name] = of
            # Odoo itself makes a `lambda` of a constant.
            elif field.default.__code__.co_name == "<lambda>" and "/odoo/orm/" not in field.default.__code__.co_filename:
                left.append(f"{model}.{name}")
    if found:
        code += ["\n\n", f"class {''.join(part.capitalize() for part in model.replace('_', '.').split('.'))}(models.Model):\n", f"    _inherit = {model!r}\n"]
        for name, (own, body, where) in found.items():
            code += ["\n", f"    # {where}\n", f"    def _default_of_{name}({own}):\n", f"        return {body}\n"]
with open(out, "w") as f:
    f.write("".join(code))
print("DEFAULTS", code.count("\n"), "left", left)
