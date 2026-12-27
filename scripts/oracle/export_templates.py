# Writes the Python that Odoo makes of the QWeb templates of a move's document, a
# module each, for ruff to compile, and what they were made of: a template that
# somebody changed or added to has another sum, and is refused where it is met.
#
# Run through `odoo-bin shell` on a database with posted moves of every type.
# TEMPLATES_OUT is the directory. The numbers that the views have in this database
# are left out.
import json
import os
import re

SUMS = open(os.environ["TEMPLATES_SQL"]).read()
LANGUAGE = "en_US"
HEAD = '''# {key}, as Odoo 19.0 at {revision} compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent

'''

Qweb = type(env["ir.qweb"])
made = {}
real = Qweb._generate_code


def seen(self, template):
    code, options, name = real(self, template)
    if code is not None and options["lang"] == LANGUAGE:
        made[options["ref_name"]] = (code, options["ref"], name)
    return code, options, name


Qweb._generate_code = seen
env.registry.clear_cache("templates")
env.cr.execute("SELECT min(id) FROM account_move GROUP BY move_type, state")
for move, in env.cr.fetchall():
    move = env["account.move"].browse(move)
    report = env["ir.actions.report"].with_context(allowed_company_ids=move.company_id.ids, lang=LANGUAGE)
    for proforma in (False, True):
        try:
            report._render_qweb_html("account.account_invoices", move.ids, data={"proforma": proforma})
        except Exception as e:
            print("NOT RENDERED", move, e)
out = os.environ["TEMPLATES_OUT"]
index = {}
for key, (code, ref, name) in sorted(made.items()):
    plain = re.sub(rf"\b(template_\w+?)_{ref}(?=_|\b)", r"\1", code)
    plain = plain.replace(f"'ref': {ref},", f"'ref': {key!r},")
    plain = plain.replace(f"QwebCallParameters(self.env.context, {ref}, ", f"QwebCallParameters(self.env.context, {key!r}, ")
    plain = plain.replace(f"values['viewid'] = {ref}\n", "values['viewid'] = None\n")
    plain = re.sub(rf"(__qweb_loaded_(?:options|codes)'\])\[{ref}\] = ", r"\1", plain).replace("code = None\n", "code = None\n", 1)
    # Of what it says is loaded only the name, by which it is asked for.
    plain = re.sub(r"    self\.env\.context\['__qweb_loaded_(options|codes)'\]self", r"    self", plain)
    assert not re.search(rf"\b{ref}\b", re.sub(r"'[^'\n]*'", "", plain)), (key, ref)
    functions = re.findall(r"^template_functions\['(\w+)'\] = \w+$", plain, re.M)
    plain = re.sub(r"^template_functions(\['\w+'\])? = .*$\n?", "", plain, flags=re.M).rstrip()
    plain += "\ntemplate_functions = {\n" + "".join(f"    {f!r}: {f},\n" for f in functions) + "}\n"
    module = re.sub(r"\W", "_", key)
    index[key] = (module, re.sub(rf"_{ref}$", "", name))
    open(f"{out}/{module}.py", "w").write(HEAD.format(key=key, revision=os.environ["ODOO_REVISION"]) + plain)
lines = ["# Which module a template is compiled in. By scripts/oracle/export_templates.py.\n", "from odoo import models\n", "from odoo_rs import template_key\n"]
lines += [f"from odoo_rs.qweb import {module}\n" for module, _ in index.values()]
lines += ["\n\nclass IrQweb(models.AbstractModel):\n", "    _inherit = 'ir.qweb'\n\n", "    def _compile(self, template):\n",
          "        # Refused unless the database has the template that was compiled.\n", "        return TEMPLATES[template_key(self.env, template)]\n\n\n", "TEMPLATES = {\n"]
lines += [f"    {key!r}: ({module}.template_functions, {name!r}, {module}.template_options),\n" for key, (module, name) in index.items()]
open(f"{out}/index.py", "w").write("".join(lines) + "}\n")
env.cr.execute(SUMS, [sorted(index), LANGUAGE])
with open(f"{out}/templates.tsv", "w") as f:
    f.write("# The templates that are compiled, and the sum of the views that each is made of. By scripts/oracle/export_templates.py.\nkey\tlanguage\tsum\n")
    f.writelines(f"{key}\t{LANGUAGE}\t{total}\n" for key, total in env.cr.fetchall())
# What a bundle of files consists of, which its address does not say.
bundles = sorted({name for code, _, _ in made.values() for name in re.findall(r"_get_asset_nodes\(\s*'([\w.]+)'", code)})
with open(f"{out}/bundles.tsv", "w") as f:
    f.write("# The bundles that the templates ask for, and whether each has styles and scripts. By scripts/oracle/export_templates.py.\nbundle\tcss\tjs\n")
    for name in bundles:
        bundle = env["ir.qweb"]._get_asset_bundle(name)
        f.write(f"{name}\t{int(bool(bundle.stylesheets))}\t{int(bool(bundle.javascripts))}\n")
print("TEMPLATES", len(index), "BUNDLES", len(bundles))
