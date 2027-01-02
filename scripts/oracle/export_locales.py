# /// script
# requires-python = ">=3.10"
# dependencies = ["babel"]
# ///
"""What babel knows of the languages that Odoo has, as far as od-invoice asks.

usage: export_locales.py <odoo checkout> > harvest/locales.tsv

A row is a language of `res.lang.csv`, what is asked of it, and babel's answer
as JSON: how a list is joined in each style, the names of months and days as a
date has them, and the patterns that `%x` and `%X` stand for.
"""
import csv
import json
import sys

import babel

print(f"# babel {babel.__version__}, by scripts/oracle/export_locales.py")
print("language\twhat\ttext")
langs = csv.DictReader(open(f"{sys.argv[1]}/odoo/addons/base/data/res.lang.csv", encoding="utf-8"))
for code in sorted(row["code"] for row in langs):
    try:
        locale = babel.Locale.parse(code)
    except Exception:  # noqa: BLE001
        # Odoo then takes the locale of the server, which is not a fact of the language.
        continue
    rows = {}
    for style, patterns in sorted(locale.list_patterns.items()):
        for part, pattern in sorted(patterns.items()):
            rows[f"list.{style}.{part}"] = pattern
    for width in ("wide", "abbreviated"):
        for month, name in sorted(locale.months["format"][width].items()):
            rows[f"month.{width}.{month}"] = name
        for day, name in sorted(locale.days["format"][width].items()):
            rows[f"day.{width}.{day}"] = name
    for half in ("am", "pm"):
        rows[f"period.abbreviated.{half}"] = locale.day_periods["format"]["abbreviated"][half]
    rows["date.short"] = locale.date_formats["short"].pattern
    rows["time.medium"] = locale.time_formats["medium"].pattern
    for what, text in rows.items():
        print(code, what, json.dumps(text, ensure_ascii=False), sep="\t")
