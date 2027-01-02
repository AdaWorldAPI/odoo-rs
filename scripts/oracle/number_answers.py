"""What python-stdnum says of tax numbers and `phonenumbers` of telephone numbers, for a test of
od-invoice. The numbers are those that the libraries have as examples, and ones near them.

usage: python scripts/oracle/number_answers.py     with the Python that runs Odoo
"""
import importlib
import json
import pathlib
import random
import re
import sys

import phonenumbers
from phonenumbers.phonenumberutil import NumberParseException
from stdnum.util import get_cc_module

here = pathlib.Path(__file__).resolve().parents[2]
fixtures = here / "crates/od-invoice/tests/fixtures"
draw = random.Random(1)
known = re.findall(r"^    '(\w+)/(\w+)': ", (here / "vendor/python/stdnum/countries.py").read_text(), re.M)
# A number of Singapore can have a year, which is asked of the day that it is.
known = [(country, name) for country, name in known if country != "sg"]
MORE = ["", "x", "0", "000000000", "１２３４５６７８９", "–", "12 34.5/6-7"]


def near(number):
    """ One or two of its digits are others, or a sign is more or less. """
    signs = list(number)
    for _ in range(draw.choice([1, 1, 2])):
        at = draw.randrange(len(signs)) if signs else 0
        signs[at:at + draw.choice([0, 1, 1, 1])] = draw.choice(["", *"0123456789", "-", ".", " ", "A"])
    return "".join(signs)


def answer(module, name, number):
    """ What the function gives, or that it raises. """
    if not hasattr(module, name):
        return None
    try:
        return [getattr(module, name)(number)]
    except Exception:
        return "raises"


with open(fixtures / "tax_numbers.ndjson", "w") as f:
    for country, name in known:
        module = get_cc_module(country, name)
        doc = importlib.import_module(module.__name__).__doc__
        given = re.findall(r">>> \w+\('([^']*)'", doc)
        given = list(dict.fromkeys([*given, *(country.strip("_").upper() + number for number in given[:3]), *(near(number) for number in given for _ in range(3)), *MORE]))
        # Of a number near one that is valid few are: for each, one digit is tried.
        for number in given[:4]:
            at = [i for i, sign in enumerate(number) if sign.isdigit()]
            changed = draw.sample(at, min(2, len(at)))
            if len(changed) == 2:
                found = []
                for pair in range(100):
                    signs = list(number)
                    signs[changed[0]], signs[changed[1]] = f"{pair:02}"
                    if module.is_valid("".join(signs)):
                        found.append("".join(signs))
                given += draw.sample(found, min(3, len(found)))
        for number in dict.fromkeys(given):
            f.write(json.dumps([country, name, number, *(answer(module, of, number) for of in ("is_valid", "compact", "format"))], ensure_ascii=False) + "\n")

REGIONS = sorted(phonenumbers.SUPPORTED_REGIONS)
with open(fixtures / "telephone_numbers.ndjson", "w") as f:
    for _ in range(1500):
        region = draw.choice(REGIONS)
        example = phonenumbers.example_number_for_type(region, draw.randrange(11)) or phonenumbers.example_number("DE")
        number = phonenumbers.format_number(example, draw.randrange(4))
        number = draw.choice([number, number, near(number), "00" + phonenumbers.format_number(example, 0)[1:], phonenumbers.format_number(example, 0)[1:]])
        region = draw.choice([region, region, "DE", "BE", None])
        try:
            of = phonenumbers.parse(number, region, keep_raw_input=True)
            said = [of.country_code, [phonenumbers.format_number(of, how) for how in range(4)], phonenumbers.is_possible_number_with_reason(of), phonenumbers.is_valid_number(of)]
        except NumberParseException:
            said = None
        f.write(json.dumps([number, region, said], ensure_ascii=False) + "\n")
