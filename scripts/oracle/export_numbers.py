"""Takes what Odoo uses of python-stdnum, the library by which it checks and writes the tax
numbers of a country, into vendor/python/stdnum, to be compiled like Odoo's own code.

The modules stay as they are, but for what the compiler does not take: what `import *` takes
is named, a module that only has what another one has is that one, a name has one value, and
no module is a value. The signs that count as a hyphen or a digit are written out instead of
looked up by their names in Unicode. `countries.py` is made here, for which modules there are is a question to the
file system. Their licence is the LGPL 2.1 or later, as each file says.

Odoo defines what it does with a telephone number twice, for where the library `phonenumbers`
is not installed. vendor/python/phone_validation.py has what it defines with it.

usage: python scripts/oracle/export_numbers.py <odoo>     with the Python that runs Odoo
"""
import ast
import importlib
import pathlib
import pkgutil
import re
import sys
import textwrap

import stdnum
from stdnum import exceptions, util

here = pathlib.Path(__file__).resolve().parents[2]
out = here / "vendor/python/stdnum"
library = pathlib.Path(stdnum.__file__).parent
# One that asks the European Union who has a number, which Odoo does in its own way: no
# country has it.
LEFT_OUT = {"eu"}
USED = ("is_valid", "compact", "format")

code = (pathlib.Path(sys.argv[1]) / "addons/base_vat/models/res_partner.py").read_text()
asked = set(re.findall(r"get_cc_module\(['\"](\w+)['\"], ?['\"](\w+)['\"]\)", code))
countries = [module.name.rstrip("_") for module in pkgutil.iter_modules([str(library)]) if module.ispkg and len(module.name.rstrip("_")) == 2]
asked |= {(country, "vat") for country in countries if country not in LEFT_OUT}
found = {(country, name): module.__name__ for country, name in sorted(asked) if (module := util.get_cc_module(country, name))}

# What those take of each other.
needed, left = set(), {*found.values(), "stdnum.luhn", "stdnum.be.vat", "stdnum.fr.siret", "stdnum.iso7064.mod_97_10"}
while left:
    name = left.pop()
    needed.add(name)
    for node in ast.walk(ast.parse(pathlib.Path(importlib.import_module(name).__file__).read_text())):
        if isinstance(node, ast.ImportFrom) and (node.module or "").split(".")[0] == "stdnum":
            for alias in node.names:
                try:
                    of = importlib.import_module(f"{node.module}.{alias.name}").__name__
                except ImportError:
                    of = node.module
                if of not in needed and not of.startswith("stdnum.eu") and of not in ("stdnum", "stdnum.util", "stdnum.exceptions"):
                    left.add(of)

# What a module has of its own.
own = {name: any(isinstance(node, ast.FunctionDef) for node in ast.parse(pathlib.Path(importlib.import_module(name).__file__).read_text()).body) for name in needed}
CHANGED = {
    "stdnum.sk.dph": [("from stdnum.sk import rc\n", "from stdnum.cz import rc\n")],
    "stdnum.de.stnr": [("_number_formats_per_region = dict(\n", "_formats = dict(\n"), ("if region not in _number_formats_per_region:", "if region not in _formats:"), ("return [_number_formats_per_region[region]]", "return [_formats[region]]"), ("return _number_formats_per_region.values()", "return _formats.values()")],
    "stdnum.th.tin": [("_tin_modules = (moa, pin)\n", """
class _Moa:
    def is_valid(self, number):
        return moa.is_valid(number)

    def validate(self, number):
        return moa.validate(number)

    def format(self, number):
        return moa.format(number)


class _Pin:
    def is_valid(self, number):
        return pin.is_valid(number)

    def validate(self, number):
        return pin.validate(number)

    def format(self, number):
        return pin.format(number)


_tin_modules = (_Moa(), _Pin())
""")],
}
errors = [name for name, of in vars(exceptions).items() if isinstance(of, type) and issubclass(of, exceptions.ValidationError)]
STAR = "from stdnum.exceptions import *"


def write(name, text):
    path = out / (name.removeprefix("stdnum.").replace(".", "/") + ".py")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


assert [name for name in needed if not own[name]] == ["stdnum.sk.rc"]
needed.remove("stdnum.sk.rc")
for name in sorted(needed):
    text = pathlib.Path(importlib.import_module(name).__file__).read_text()
    names = {node.id for node in ast.walk(ast.parse(text)) if isinstance(node, ast.Name)}
    uses = [error for error in errors if error in names]
    for old, new in CHANGED.get(name, ()):
        assert text.count(old) == 1, (name, old)
        text = text.replace(old, new)
    assert not uses or text.count(STAR) == 1, name
    write(name, text.replace(STAR, f"from stdnum.exceptions import {', '.join(uses)}" if uses else ""))

text = (library / "util.py").read_text()
head = text[:text.index('"""')]
functions = {node.name: ast.get_source_segment(text, node) for node in ast.parse(text).body if isinstance(node, ast.FunctionDef)}
signs = ",\n".join(f"    {sign!r}: {plain!r}" for sign, plain in util._char_map.items())
write("util", f'''{head}"""Common utility functions for other stdnum modules, those of them that are used."""
import re

from stdnum.exceptions import InvalidFormat

_digits_re = re.compile({util._digits_re.pattern!r})

_char_map = {{
{signs},
}}


{functions["_clean_chars"]}


def clean(number, deletechars=''):
    """Remove the specified characters from the supplied number."""
    try:
        number = ''.join(x for x in number)
    except Exception:
        raise InvalidFormat()
    return ''.join(x for x in _clean_chars(number) if x not in deletechars)


{functions["isdigits"]}


def to_unicode(text):
    """Convert the specified text to a unicode string, which each is."""
    return text
''')

names = {module: re.sub(r"\W", "_", module.removeprefix("stdnum.")).title().replace("_", "") for module in found.values()}
lines = ['"""Which module of stdnum checks the numbers of a country. By scripts/oracle/export_numbers.py."""\n']
lines += [f"from {module.rpartition('.')[0]} import {module.rpartition('.')[2]} as {name.lower()}\n" for module, name in sorted(names.items())]
for module, name in sorted(names.items()):
    there = [function for function in USED if hasattr(importlib.import_module(module), function)]
    lines.append(f"\n\nclass {name}:\n" + "\n".join(f"    def {function}(self, number):\n        return {name.lower()}.{function}(number)\n" for function in there))
lines.append("\n\n_modules = {\n" + "".join(f"    {country + '/' + name!r}: {names[module]}(),\n" for (country, name), module in found.items()) + "}\n")
lines.append('''

def get_cc_module(cc, name):
    """Find the country-specific named module."""
    return _modules.get(cc.lower() + '/' + name)
''')
write("countries", "".join(lines))
phone = (pathlib.Path(sys.argv[1]) / "addons/phone_validation/tools/phone_validation.py").read_text()
(with_library,) = [node for node in ast.parse(phone).body if isinstance(node, ast.Try)]
kept = [textwrap.dedent("    " + ast.get_source_segment(phone, node)) for node in with_library.body]
(here / "vendor/python/phone_validation.py").write_text("\n\n".join([
    "# Part of Odoo. See LICENSE file for full copyright and licensing details.\n# By scripts/oracle/export_numbers.py.",
    "from odoo.exceptions import UserError\nfrom odoo.tools import LazyTranslate",
    kept[0], "_lt = LazyTranslate(__name__, default_lang='en_US')", *("\n" + function for function in kept[1:]),
]) + "\n")
print("".join(f'    {{ name = "{name}", path = "vendor/python/{name.replace(".", "/")}.py", beside = true }},\n' for name in sorted({*needed, "stdnum.util", "stdnum.countries"})))
print(", ".join(f'"stdnum.countries.{name}"' for name in sorted(names.values())))
