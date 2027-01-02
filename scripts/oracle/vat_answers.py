"""Whether Odoo takes a tax number for one of a country (`_check_vat_number`), and how it
writes it (`_format_vat_number`), for a test of od-invoice: of the numbers in tax_numbers.ndjson
and of some that Odoo has methods of its own for.

usage: odoo-bin shell -d <database with base_vat> < scripts/oracle/vat_answers.py     with
FIXTURES, the directory of the fixtures
"""
import json
import os
import pathlib
import re

fixtures = pathlib.Path(os.environ["FIXTURES"])
given = {}
for line in open(fixtures / "tax_numbers.ndjson"):
    country, _, number, *_ = json.loads(line)
    given.setdefault(country.strip("_").upper(), {})[number] = None
partner = env["res.partner"]
source = type(partner)._check_vat_number.__globals__
numbers = [
    "1792060346001", "1792060346", "8071592153", "K91402501H", "1234567FA", "ABC010203AB9", "CHE-123.456.788 TVA", "CHE123456788MWST", "23 334 175 221",
    "179 260 346", "27.01.96.3", "10:20", "310175397400003", "200000000000003", "12345678901234", "04595257", "24AAGCC7144L6ZE", "27AAPFU0939F1ZV", "U12345675",
    "000012345678901", "1-3-05-01234-5", "98012345678K", "11201220K", "8071592153", "12345676-2-41", "V-12345678-9", "J309272292", "0100233488", "0100233488-001", "049093009421",
]
countries = {match[1].upper() for name in dir(type(partner)) if (match := re.fullmatch(r"(?:check|format)_vat_([a-z]{2})", name))}


def answer(act):
    try:
        found = act()
        return [found if isinstance(found, str) else bool(found)]
    except Exception:
        return "raises"


with open(fixtures / "vat.ndjson", "w") as f:
    for country in sorted(countries | set(given)):
        if country in ("SG", "EU"):
            continue
        for number in [*list(given.get(country, {}))[:40], *(numbers if country in countries else numbers[:3])]:
            row = [country, number, answer(lambda: partner._check_vat_number(country, number)), answer(lambda: partner._format_vat_number(country, number))]
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
