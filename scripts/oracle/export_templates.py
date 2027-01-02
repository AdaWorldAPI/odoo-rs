# Writes the Python that Odoo makes of the QWeb templates of a move's document, of the
# receipt of a payment and of the mails of a move, a module each, for ruff to compile,
# and what they were made of: a template that somebody changed or added to has another
# sum, and is refused where it is met.
#
# Run through `odoo-bin shell` on a database with posted moves of every type and a payment.
# TEMPLATES_OUT is the directory. The numbers that the views have in this database
# are left out. What Odoo makes of a template in another language has other texts and
# is the same otherwise, so those are a table, and the module asks it for them. All
# languages are loaded for that, which nothing here commits.
#
# TEMPLATES_ADDON is for a database that has this addon too, after the others are
# written: a template that the addon adds, or that is another one there, is added to
# them, the latter as `<key>@<addon>`.
import ast
import collections
import hashlib
import json
import os
import re

from lxml import html

SUMS = open(os.environ["TEMPLATES_SQL"]).read()
LANGUAGE = "en_US"
LAYOUTS = [
    # Somebody is told that a move is theirs.
    "mail.message_user_assigned", "mail.mail_notification_layout",
    "mail.mail_notification_layout_with_responsible_signature", "account_peppol.mail_notification_layout_with_responsible_signature_and_peppol", "mail.notification_preview",
    "account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata",
]
ADDON = os.environ.get("TEMPLATES_ADDON")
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


def numberless(code, key, ref):
    """ The code of a view without the number that it has in this database. """
    plain = re.sub(rf"\b(template_\w+?)_{ref}(?=_|\b)", r"\1", code)
    plain = plain.replace(f"'ref': {ref},", f"'ref': {key!r},")
    plain = plain.replace(f"QwebCallParameters(self.env.context, {ref}, ", f"QwebCallParameters(self.env.context, {key!r}, ")
    plain = plain.replace(f"values['viewid'] = {ref}\n", "values['viewid'] = None\n")
    plain = re.sub(rf"(__qweb_loaded_(?:options|codes)'\])\[{ref}\] = ", r"\1", plain).replace("code = None\n", "code = None\n", 1)
    # Of what it says is loaded only the name, by which it is asked for.
    plain = re.sub(r"    self\.env\.context\['__qweb_loaded_(options|codes)'\]self", r"    self", plain)
    assert not re.search(rf"\b{ref}\b", re.sub(r"'[^'\n]*'", "", plain)), (key, ref)
    return plain


languages = env["res.lang"].with_context(active_test=False).search([])
languages.active = True
languages = sorted(languages.mapped("code"))
env["ir.module.module"].search([])._update_translations(languages, True)
env.flush_all()
env.invalidate_all()
env.registry.clear_all_caches()

Qweb._generate_code = seen
env.registry.clear_cache("templates")
# A document is in the language of who gets it.
env["res.partner"].with_context(active_test=False).search([]).lang = LANGUAGE
env.flush_all()
env.cr.execute("SELECT min(id) FROM account_move GROUP BY move_type, state")
for move, in env.cr.fetchall():
    move = env["account.move"].browse(move)
    report = env["ir.actions.report"].with_context(allowed_company_ids=move.company_id.ids, lang=LANGUAGE)
    for proforma in (False, True):
        try:
            report._render_qweb_html("account.account_invoices", move.ids, data={"proforma": proforma})
        except Exception as e:
            print("NOT RENDERED", move, e)
# The receipt of a payment, of each kind once.
env.cr.execute("SELECT min(id) FROM account_payment GROUP BY payment_type, partner_type, state")
payments = env.cr.fetchall()
assert payments or ADDON, "a database without a payment would leave out the receipt"
for payment, in payments:
    payment = env["account.payment"].browse(payment)
    report = env["ir.actions.report"].with_context(allowed_company_ids=payment.company_id.ids, lang=LANGUAGE)
    report._render_qweb_html("account.report_payment_receipt", payment.ids)
# What a mail is put into, and what a PDF with an electronic invoice says of itself.
for key in LAYOUTS:
    if env.ref(key, raise_if_not_found=False):
        env["ir.qweb"].with_context(lang=LANGUAGE)._generate_code(key)
out = os.environ["TEMPLATES_OUT"]
Qweb._generate_code = real

# The text of a mail is a template in a field, which Odoo compiles anew each time.
# It knows it by no name, and numbers what it makes.
ETREE = "etree._Element"
mails = {}
for template in env["mail.template"].with_context(active_test=False).search([("model", "=", "account.move")]):
    key = template.get_external_id()[template.id]
    # Those that `_get_mail_template` of a move gives.
    if key.startswith("account.email_template_edi_") and not ADDON:
        mails[key] = {language: template.with_context(lang=language).body_html for language in languages}


def compiled(key, language):
    """ What Odoo makes of a template in a language, or None where it fails: some
    translations of a mail have translated words of Python too. """
    key = key.partition("@")[0]
    qweb = env["ir.qweb"].with_context(lang=language)
    if key not in mails:
        return real(qweb, key)
    source = mails[key][language]
    # Its caller asks before whether it has what only an editor of templates may
    # write, and the answer is yes for each of these.
    assert env["mail.template"]._has_unsafe_expression_template_qweb(source, "account.move"), key
    try:
        return real(qweb, html.fragment_fromstring(source, create_parent="div"))
    except Exception as e:
        print("NOT COMPILED", key, language, repr(e)[:80].partition("\\n")[0])


# Some translations of a mail have the words in another order, with other
# conditions. Those are templates of their own, by the first language that has it so.
of_shape = {}
for key in mails:
    for language in sorted(languages, key=lambda code: (code != LANGUAGE, code)):
        if (there := compiled(key, language)) is None:
            continue
        shape = re.sub(rf"\b{there[2]}(?=_|\b)", "", texts(there[0])[0])
        of_shape.setdefault((key, shape), []).append(language)
def read(key, language):
    """ The names of what a template reads. """
    return {node.attr for node in ast.walk(ast.parse(compiled(key, language)[0])) if isinstance(node, ast.Attribute)}


# A translation can have a field translated, which only shows when it is rendered.
some_move = env["account.move"].search([("state", "=", "posted")], limit=1)
of_key = {}
for (key, _), of in of_shape.items():
    try:
        env.ref(key).with_context(lang=of[0])._render_field("body_html", some_move.ids)
        assert read(key, of[0]) <= read(key, LANGUAGE), "it reads what the English one does not"
    except Exception as e:
        print("NOT RENDERED", key, of, repr(e)[-300:])
        continue
    of_key[key if of[0] == LANGUAGE else f"{key}@{of[0]}"] = sorted(of)
for key, of in of_key.items():
    code, options, name = compiled(key, key.partition("@")[2] or LANGUAGE)
    own = f"template_{re.sub(r'[^0-9a-zA-Z]', '_', key)}"
    made[key] = (re.sub(rf"\b{name}(?=_|\b)", own, code), options["ref"], own)


def of_addon(key):
    return ADDON and (key.startswith(f"{ADDON}.") or key.endswith(f"@{ADDON}"))


def written(name):
    """ What a table says of the templates that are not the addon's. """
    if not ADDON:
        return []
    lines = open(f"{out}/{name}.tsv").read().rstrip("\n").split("\n")[2:]
    return [row for row in (line.split("\t") for line in lines) if not of_addon(row[0].partition("#")[0])]


# Languages that have the same share a row.
sums = collections.defaultdict(list)
for language in languages:
    env.cr.execute(SUMS, [sorted(made.keys() - of_key.keys()), language])
    for key, total in env.cr.fetchall():
        sums[key, total].append(language)
known = {(key, total): of.split(",") for key, of, total in written("templates")}
known_as = {key: key for key in made}
if ADDON:
    # As in a database without the addon.
    same = {key for key in made if all(known.get(of) == languages for of, languages in sums.items() if of[0] == key)}
    before = {key for key, _ in known}
    known_as = {key: f"{key}@{ADDON}" if key in before else key for key in made.keys() - same}
    assert all(map(of_addon, known_as.values())), known_as
    sums = known | {(known_as[key], total): of for (key, total), of in sums.items() if key in known_as}
index = {}
rows = collections.defaultdict(list)
for key, (code, ref, name) in sorted(made.items()):
    if key not in known_as:
        continue
    known_key = known_as[key]
    shape, own = texts(code)
    others = {}
    for language in of_key.get(key, languages):
        there, _, its_name = compiled(key, language)
        other_shape, others[language] = texts(re.sub(rf"\b{its_name}(?=_|\b)", name, there) if key in of_key else there)
        assert other_shape == shape, (key, language)
    # Some texts are no words, and stay in every language.
    words = [n for n, (_, text) in enumerate(own) if any(other[n][1] != text for other in others.values())]
    # The words around a text can make it another one in a language: then each
    # of its places has texts of its own.
    places = {}
    for n in words:
        said = tuple(other[n][1] for other in others.values())
        of_text = places.setdefault(own[n][1], {})
        number = of_text.setdefault(said, len(of_text))
        own[n] += (known_key if number == 0 else f"{known_key}#{number}",)
    for text, of_text in sorted(places.items()):
        for said, number in of_text.items():
            for language, translation in zip(others, said):
                if translation != text:
                    rows[known_key if number == 0 else f"{known_key}#{number}", text, translation].append(language)
    # From the end, so that the places before stay.
    raw = code.encode()
    for at, _, of in sorted((own[n] for n in words), reverse=True):
        raw = raw[:at[0]] + b"template_text(%s, lang, " % repr(of).encode() + raw[at[0]:at[1]] + b")" + raw[at[1]:]
    code = raw.decode()
    # The language that the template was loaded in, which its own functions may
    # be called outside of.
    loaded = f"lang = self.env.context['__qweb_loaded_options'][{(ETREE if key in of_key else key)!r}]['lang']\n"
    parts = re.split(r"^(def .*\n)", code, flags=re.M)
    for at in range(2, len(parts), 2):
        if "template_text(" in parts[at]:
            parts[at] = re.match(" *", parts[at])[0] + loaded + parts[at]
    code = "".join(parts)
    plain = code if key in of_key else numberless(code, key, ref)
    plain, count = re.subn(r"(__qweb_loaded_options'\]\[.*\] = )template_options$", r"\1{**template_options, 'lang': self.env.context.get('lang')}", plain, flags=re.M)
    assert count == 1, (key, count)
    functions = re.findall(r"^template_functions\['(\w+)'\] = \w+$", plain, re.M)
    plain = re.sub(r"^template_functions(\['\w+'\])? = .*$\n?", "", plain, flags=re.M).rstrip()
    plain += "\ntemplate_functions = {\n" + "".join(f"    {f!r}: {f},\n" for f in functions) + "}\n"
    module = re.sub(r"\W", "_", known_key)
    index[known_key] = (module, re.sub(rf"_{ref}$", "", name))
    open(f"{out}/{module}.py", "w").write(HEAD.format(key=known_key, revision=os.environ["ODOO_REVISION"], texts="from odoo_rs import template_text\n" if words else "") + plain)
    ast.parse(plain)
if ADDON:
    others = re.findall(r"^    '(.+?)': \((\w+)\.template_functions, '(\w+)'", open(f"{out}/index.py").read(), re.M)
    index |= {key: (module, name) for key, module, name in others if not of_addon(key)}
    index = dict(sorted(index.items()))
lines = ["# Which module a template is compiled in. By scripts/oracle/export_templates.py.\n", "from odoo import models\n", "from odoo_rs import template_key\n"]
lines += [f"from odoo_rs.qweb import {module}\n" for module, _ in index.values()]
lines += ["\n\nclass IrQweb(models.AbstractModel):\n", "    _inherit = 'ir.qweb'\n\n", "    def _compile(self, template):\n",
          "        # Refused unless the database has the template that was compiled.\n", "        return TEMPLATES[template_key(self.env, template)]\n\n\n", "TEMPLATES = {\n"]
lines += [f"    {key!r}: ({module}.template_functions, {name!r}, {module}.template_options),\n" for key, (module, name) in index.items()]
open(f"{out}/index.py", "w").write("".join(lines) + "}\n")
for key, of in of_key.items():
    for language in of:
        sums[key, hashlib.md5(mails[key.partition("@")[0]][language].encode()).hexdigest()].append(language)
with open(f"{out}/templates.tsv", "w") as f:
    f.write("# The templates that are compiled, and the sum of the views that each is made of, or of the text of a mail. By scripts/oracle/export_templates.py.\nkey\tlanguages\tsum\n")
    f.writelines(f"{key}\t{','.join(of)}\t{total}\n" for (key, total), of in sorted(sums.items()))
texts_of = {(key, json.loads(text), json.loads(translation)): of.split(",") for key, text, of, translation in written("texts")}
with open(f"{out}/texts.tsv", "w") as f:
    f.write("# The texts of the templates in other languages. By scripts/oracle/export_templates.py.\ntemplate\tterm\tlanguages\ttranslation\n")
    for (key, text, translation), of in sorted((texts_of | rows).items()):
        text, translation = (json.dumps(t, ensure_ascii=False) for t in (text, translation))
        f.write(f"{key}\t{text}\t{','.join(of)}\t{translation}\n")
# What a bundle of files consists of, which its address does not say.
bundles = sorted({name for name, *_ in written("bundles")} | {name for code, _, _ in made.values() for name in re.findall(r"_get_asset_nodes\(\s*'([\w.]+)'", code)})
with open(f"{out}/bundles.tsv", "w") as f:
    f.write("# The bundles that the templates ask for, and whether each has styles and scripts. By scripts/oracle/export_templates.py.\nbundle\tcss\tjs\n")
    for name in bundles:
        bundle = env["ir.qweb"]._get_asset_bundle(name)
        f.write(f"{name}\t{int(bool(bundle.stylesheets))}\t{int(bool(bundle.javascripts))}\n")
print("TEMPLATES", len(index), "TEXTS", len(rows), "BUNDLES", len(bundles))
