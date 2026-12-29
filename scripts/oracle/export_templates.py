# Writes the Python that Odoo makes of the QWeb templates of a move's document, a
# module each, for ruff to compile, and what they were made of: a template that
# somebody changed or added to has another sum, and is refused where it is met.
#
# Run through `odoo-bin shell` on a database with posted moves of every type.
# TEMPLATES_OUT is the directory. The numbers that the views have in this database
# are left out. What Odoo makes of a template in another language has other texts and
# is the same otherwise, so those are a table, and the module asks it for them. All
# languages are loaded for that, which nothing here commits.
import ast
import collections
import json
import os
import re

SUMS = open(os.environ["TEMPLATES_SQL"]).read()
LANGUAGE = "en_US"
HEAD = '''# {key}, as Odoo 19.0 at {revision} compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent
{texts}
'''

Qweb = type(env["ir.qweb"])
made = {}
real = Qweb._generate_code


def seen(self, template):
    code, options, name = real(self, template)
    if code is not None and options["lang"] == LANGUAGE:
        made[options["ref_name"]] = (code, options["ref"], name)
    return code, options, name


def texts(code):
    """ The texts of a template's code and where each is, and the code without
    them. Those that tell where it failed are none. """
    lines, found = [0], []
    for line in code.encode().splitlines(keepends=True):
        lines.append(lines[-1] + len(line))

    class Without(ast.NodeTransformer):
        def visit_Assign(self, node):
            to = ast.unparse(node.targets[0])
            if to == "template_options" or "_qweb_error_path_xml" in to:
                return ast.Pass()
            return self.generic_visit(node)

        def visit_JoinedStr(self, node):
            before = len(found)
            self.generic_visit(node)
            # A place in one of these is no expression of its own.
            found[before:] = [(None, text) for _, text in found[before:]]
            return node

        def visit_Constant(self, node):
            if not isinstance(node.value, str):
                return node
            at = lines[node.lineno - 1] + node.col_offset, lines[node.end_lineno - 1] + node.end_col_offset
            found.append((at, node.value))
            return ast.Constant("")

    return ast.dump(Without().visit(ast.parse(code))), found


languages = env["res.lang"].with_context(active_test=False).search([])
languages.active = True
languages = sorted(languages.mapped("code"))
env["ir.module.module"].search([])._update_translations(languages, True)
env.flush_all()
env.invalidate_all()
env.registry.clear_all_caches()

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
rows = collections.defaultdict(list)
for key, (code, ref, name) in sorted(made.items()):
    shape, own = texts(code)
    others = {}
    for language in languages:
        there = real(env["ir.qweb"].with_context(lang=language), key)[0]
        other_shape, others[language] = texts(there)
        assert other_shape == shape, (key, language)
    # Some texts are no words, and stay in every language.
    words = [n for n, (_, text) in enumerate(own) if any(other[n][1] != text for other in others.values())]
    for text in sorted({own[n][1] for n in words}):
        for language, other in others.items():
            (translation,) = {other[n][1] for n in words if own[n][1] == text}
            if translation != text:
                rows[key, text, translation].append(language)
    # From the end, so that the places before stay.
    raw = code.encode()
    for at in sorted((own[n][0] for n in words), reverse=True):
        raw = raw[:at[0]] + b"template_text(%s, lang, " % repr(key).encode() + raw[at[0]:at[1]] + b")" + raw[at[1]:]
    code = raw.decode()
    # The language that the template was loaded in, which its own functions may
    # be called outside of.
    loaded = f"lang = self.env.context['__qweb_loaded_options'][{key!r}]['lang']\n"
    parts = re.split(r"^(def .*\n)", code, flags=re.M)
    for at in range(2, len(parts), 2):
        if "template_text(" in parts[at]:
            parts[at] = re.match(" *", parts[at])[0] + loaded + parts[at]
    code = "".join(parts)
    plain = re.sub(rf"\b(template_\w+?)_{ref}(?=_|\b)", r"\1", code)
    plain = plain.replace(f"'ref': {ref},", f"'ref': {key!r},")
    plain = plain.replace(f"QwebCallParameters(self.env.context, {ref}, ", f"QwebCallParameters(self.env.context, {key!r}, ")
    plain = plain.replace(f"values['viewid'] = {ref}\n", "values['viewid'] = None\n")
    plain = re.sub(rf"(__qweb_loaded_(?:options|codes)'\])\[{ref}\] = ", r"\1", plain).replace("code = None\n", "code = None\n", 1)
    # Of what it says is loaded only the name, by which it is asked for.
    plain = re.sub(r"    self\.env\.context\['__qweb_loaded_(options|codes)'\]self", r"    self", plain)
    assert not re.search(rf"\b{ref}\b", re.sub(r"'[^'\n]*'", "", plain)), (key, ref)
    plain, count = re.subn(r"(__qweb_loaded_options'\]\[.*\] = )template_options$", r"\1{**template_options, 'lang': self.env.context.get('lang')}", plain, flags=re.M)
    assert count == 1, (key, count)
    functions = re.findall(r"^template_functions\['(\w+)'\] = \w+$", plain, re.M)
    plain = re.sub(r"^template_functions(\['\w+'\])? = .*$\n?", "", plain, flags=re.M).rstrip()
    plain += "\ntemplate_functions = {\n" + "".join(f"    {f!r}: {f},\n" for f in functions) + "}\n"
    module = re.sub(r"\W", "_", key)
    index[key] = (module, re.sub(rf"_{ref}$", "", name))
    open(f"{out}/{module}.py", "w").write(HEAD.format(key=key, revision=os.environ["ODOO_REVISION"], texts="from odoo_rs import template_text\n" if words else "") + plain)
    ast.parse(plain)
lines = ["# Which module a template is compiled in. By scripts/oracle/export_templates.py.\n", "from odoo import models\n", "from odoo_rs import template_key\n"]
lines += [f"from odoo_rs.qweb import {module}\n" for module, _ in index.values()]
lines += ["\n\nclass IrQweb(models.AbstractModel):\n", "    _inherit = 'ir.qweb'\n\n", "    def _compile(self, template):\n",
          "        # Refused unless the database has the template that was compiled.\n", "        return TEMPLATES[template_key(self.env, template)]\n\n\n", "TEMPLATES = {\n"]
lines += [f"    {key!r}: ({module}.template_functions, {name!r}, {module}.template_options),\n" for key, (module, name) in index.items()]
open(f"{out}/index.py", "w").write("".join(lines) + "}\n")
# Languages that have the same share a row.
sums = collections.defaultdict(list)
for language in languages:
    env.cr.execute(SUMS, [sorted(index), language])
    for key, total in env.cr.fetchall():
        sums[key, total].append(language)
with open(f"{out}/templates.tsv", "w") as f:
    f.write("# The templates that are compiled, and the sum of the views that each is made of. By scripts/oracle/export_templates.py.\nkey\tlanguages\tsum\n")
    f.writelines(f"{key}\t{','.join(of)}\t{total}\n" for (key, total), of in sorted(sums.items()))
with open(f"{out}/texts.tsv", "w") as f:
    f.write("# The texts of the templates in other languages. By scripts/oracle/export_templates.py.\ntemplate\tterm\tlanguages\ttranslation\n")
    for (key, text, translation), of in sorted(rows.items()):
        text, translation = (json.dumps(t, ensure_ascii=False) for t in (text, translation))
        f.write(f"{key}\t{text}\t{','.join(of)}\t{translation}\n")
# What a bundle of files consists of, which its address does not say.
bundles = sorted({name for code, _, _ in made.values() for name in re.findall(r"_get_asset_nodes\(\s*'([\w.]+)'", code)})
with open(f"{out}/bundles.tsv", "w") as f:
    f.write("# The bundles that the templates ask for, and whether each has styles and scripts. By scripts/oracle/export_templates.py.\nbundle\tcss\tjs\n")
    for name in bundles:
        bundle = env["ir.qweb"]._get_asset_bundle(name)
        f.write(f"{name}\t{int(bool(bundle.stylesheets))}\t{int(bool(bundle.javascripts))}\n")
print("TEMPLATES", len(index), "TEXTS", len(rows), "BUNDLES", len(bundles))
