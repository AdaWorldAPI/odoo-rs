"""Compares vendor/python/iban_small.py with Odoo's validate_iban: on an IBAN of every
country that Odoo knows, and on what comes out when some of it is changed by chance.
Exits 1 on a difference.

usage: iban_small.py <odoo checkout> [how many of each] [seed]
"""
import collections
import importlib.util
import pathlib
import random
import re
import sys

source = sys.argv[1]
count = sys.argv[2] if len(sys.argv) > 2 else 50
seed = sys.argv[3] if len(sys.argv) > 3 else 1
sys.path.insert(0, source)
import odoo.init  # noqa: E402, F401
import odoo.addons  # noqa: E402

odoo.addons.__path__.append(source + "/addons")
from odoo.addons.base_iban.models import res_partner_bank as odoos  # noqa: E402
from odoo.exceptions import ValidationError  # noqa: E402

where = pathlib.Path(__file__).parents[2] / "vendor/python/iban_small.py"
spec = importlib.util.spec_from_file_location("iban_small", where)
small = importlib.util.module_from_spec(spec)
spec.loader.exec_module(small)
draw = random.Random(int(seed))


def fits(of, number):
    try:
        of.validate_iban(number)
    except ValidationError:
        return False
    return True


def one(country, template):
    """A number with the right check digits. The template of Iceland begins with FS."""
    filled = re.sub("[A-Zk]", lambda _: draw.choice("0123456789" * 3 + "ABCXYZ"), template[4:].replace(" ", ""))
    digits = "".join(str(int(char, 36)) for char in filled + country + "00")
    return f"{country}{98 - int(digits) % 97:02}{filled}"


counts = collections.Counter()
for number in [None, "", "x", *(one(country.upper(), template) for country, template in odoos._map_iban_template.items() for _ in range(int(count)))]:
    if number and draw.random() < 0.5:
        at = draw.randrange(len(number))
        number = number[:at] + draw.choice(["", " ", "-", "7", "é", number[at].lower(), "٣"]) + number[at + 1:]
    there, here = fits(odoos, number), fits(small, number)
    counts["an IBAN" if there else "none"] += 1
    if there != here:
        counts["different"] += 1
        print(repr(number), there, here, file=sys.stderr)
print(dict(counts))
sys.exit(bool(counts["different"]))
