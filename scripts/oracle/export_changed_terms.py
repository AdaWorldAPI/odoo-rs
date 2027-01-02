"""Takes what Odoo does when a text is changed whose terms have translations, which is the
last part of `BaseString.write` and what that asks, into harvest/registry/terms.py, as a
method of every model. The rest of `write` is od-orm's.

usage: python scripts/oracle/export_changed_terms.py <odoo checkout>
"""
import ast
import pathlib
import subprocess
import sys
import textwrap

checkout = pathlib.Path(sys.argv[1])
file = "odoo/orm/fields_textual.py"
text = (checkout / file).read_text()
commit = subprocess.run(["git", "-C", checkout, "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
[base] = [node for node in ast.parse(text).body if isinstance(node, ast.ClassDef) and node.name == "BaseString"]
methods = {node.name: node for node in base.body if isinstance(node, ast.FunctionDef)}


def lines(first, last):
    return "\n".join(text.split("\n")[first - 1:last])


def whole(name):
    return lines(methods[name].lineno, methods[name].end_lineno)


write = methods["write"].body
[start] = [at for at, node in enumerate(write) if ast.unparse(node) == "new_translations_list = []"]
last = write[-1]
assert isinstance(last, ast.For) and ast.unparse(last.body) == "self._update_cache(record, new_translation, dirty=True)", ast.unparse(last)
body = lines(write[start].lineno, write[-2].end_lineno)

out = f'''# How Odoo 19.0 at {commit} changes a text whose terms have translations, {file}:{write[start].lineno}-{write[-2].end_lineno}. By scripts/oracle/export_changed_terms.py.
from collections import defaultdict

from odoo import models
from odoo_rs.close import get_close_matches
from odoo_rs.terms import html_terms


class Terms:
    """A field of HTML and what the database has of it for a record."""

    def __init__(self, stored):
        self.stored = stored
        self.translate = html_terms()

    def _get_stored_translations(self, record):
        return self.stored

{whole("get_trans_terms")}

{whole("get_text_content")}

{whole("get_translation_dictionary")}

    def new_translations(self, records, cache_value, lang):
{body}
        return new_translations_list[0]


class Base(models.AbstractModel):
    _inherit = 'base'

    def _terms_changed(self, stored, cache_value, lang):
        return Terms(stored).new_translations(self, cache_value, lang)
'''
(pathlib.Path(__file__).resolve().parents[2] / "harvest/registry/terms.py").write_text(out)
