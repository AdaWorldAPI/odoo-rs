# Writes harvest/i18n.tsv: what Odoo has in other languages for the texts of the
# compiled slice, which harvest/lower/odoo.terms.tsv lists.
#
# Run through `odoo-bin shell` on any database; HARVEST names the directory.
import collections
import json
import os

from odoo import release
from odoo.tools.translate import code_translations, get_translated_module

harvest = os.environ["HARVEST"]
wanted = collections.defaultdict(set)
for line in open(f"{harvest}/lower/odoo.terms.tsv"):
    if not line.startswith("#"):
        module, term = line.rstrip("\n").split("\t")
        wanted[get_translated_module(module)].add(json.loads(term))
# Languages that say the same share a row.
rows = collections.defaultdict(list)
for language in sorted(env["res.lang"].with_context(active_test=False).search([]).mapped("code")):
    for module, terms in wanted.items():
        known = code_translations.get_python_translations(module, language)
        for term in terms & known.keys():
            rows[module, term, known[term]].append(language)
# One that no language has is said to be so: what is not here was not looked for.
for module, terms in wanted.items():
    for term in terms - {term for of, term, _ in rows if of == module}:
        rows[module, term, term] = []
with open(f"{harvest}/i18n.tsv", "w") as out:
    out.write(f"# Odoo {release.version} at 9cd6f090a8a21d9531c70ceec7f5c51271e24168, the texts of odoo.terms.tsv in other languages. By scripts/oracle/export_terms.py.\n")
    out.write("module\tterm\tlanguages\ttranslation\n")
    for (module, term, text), languages in sorted(rows.items()):
        quoted = [json.dumps(t, ensure_ascii=False) for t in (term, text)]
        out.write("\t".join([module, quoted[0], ",".join(languages), quoted[1]]) + "\n")
print("EXPORTED", len(rows))
