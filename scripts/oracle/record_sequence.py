# Records what Odoo's sequence.mixin answers for a grid of names, dates and
# fiscal years (crates/od-posting/tests/fixtures/sequence.observed.json).
# Run through `odoo-bin shell`; OUT is the file to write. Nothing is committed.
import json
import os
from datetime import date

Move = env["account.move"]
journal = env["account.journal"].search([("type", "=", "general")], limit=1)
company = journal.company_id
NAMES = ['MISC/2025/01/0001','MISC/24-25/01/0001','INV/24-25/0001','INV/2025/00001','RINV/2025/00009','INV0001','INV/0099','2025/0007','25-0003','BNK1/2025/00001','X/2024-2025/0012','X/2024-25/12/0012','X/2023-25/0012','2025010009','INV/2025/00001/A','A-2025-12-31-0005','FACT 7','','ABC','202512/0034','99999','INV/1999/0009','INV/1899/0009','INV/2025/99999','J/2099-00/0001','R/25/13/0002','R/25/12/0002','X25Y0001','12/2025/0003','2024/2025/0009','a1b2c3','INV/2025/01/','000','1234567890','1234567890123','INV_2025.03.007x','MISC/99-00/0001','FA2025-0001-B','INV/2025/00009 bis']
DATES = [date(2025, 1, 15), date(2025, 4, 1), date(2024, 2, 29), date(2025, 3, 31), date(1999, 12, 31), date(2099, 6, 1)]
FISCAL_YEAR_ENDS = [("12", 31), ("3", 31), ("2", 28), ("6", 30), ("2", 29), ("9", 30)]

names, cases, start = {}, [], []
for name in NAMES:
    move = Move.new({"journal_id": journal.id, "date": DATES[0]})
    form, values = move._get_sequence_format_param(name)
    values = dict(values)
    seq = values.pop("seq")
    named = Move.new({"name": name, "journal_id": journal.id})
    named._compute_split_sequence()
    names[name] = {
        "reset": move._deduce_sequence_number_reset(name), "seq": seq,
        "roundtrip": form.format(seq=seq, **values), "next": form.format(seq=seq + 1, **values),
        "suffix": values.get("suffix") or "", "split": [named.sequence_prefix or "", named.sequence_number],
    }
for month, day in FISCAL_YEAR_ENDS:
    company.write({"fiscalyear_last_month": month, "fiscalyear_last_day": day})
    for today in DATES:
        for name in filter(None, NAMES):
            move = Move.new({"journal_id": journal.id, "date": today})
            first, last, year, year_end = move._get_sequence_date_range(move._deduce_sequence_number_reset(name))
            form, values = move._get_sequence_format_param(name)
            values.update({
                "seq": 1, "month": today.month,
                "year": move._truncate_year_to_length(year or first.year, values["year_length"]),
                "year_end": move._truncate_year_to_length(year_end or last.year, values["year_end_length"]),
            })
            # A draft that was never posted loses a name that does not fit its
            # date (`_compute_name`), so keeping it is the answer.
            named = Move.new({"journal_id": journal.id, "date": today, "name": name})
            cases.append([int(month), day, str(today), name, str(first), str(last), form.format(**values), named.name == name and named._sequence_matches_date()])
        for kind in ("general", "sale", "bank"):
            j = env["account.journal"].search([("type", "=", kind), ("company_id", "=", company.id)], limit=1)
            start.append([int(month), day, str(today), kind, j.code, Move.new({"journal_id": j.id, "date": today})._get_starting_sequence()])
env.cr.rollback()

provenance = {
    "source": "odoo", "source_commit": "9cd6f090a8a21d9531c70ceec7f5c51271e24168", "source_license": "LGPL-3.0",
    "kind": "OBSERVED", "recorder": "scripts/oracle/record_sequence.py",
    "cases": "[fy month, fy day, date, name, period start, period end, first name of the period, name fits the date]",
    "start": "[fy month, fy day, date, journal type, journal code, starting name]",
}
line = lambda v: json.dumps(v, ensure_ascii=False, sort_keys=True)
with open(os.environ["OUT"], "w") as f:
    f.write('{\n"provenance": ' + json.dumps(provenance, indent=1, sort_keys=True))
    f.write(',\n"names": {\n' + ",\n".join(f"{line(k)}: {line(v)}" for k, v in sorted(names.items())) + "\n}")
    for key, rows in (("cases", cases), ("start", start)):
        f.write(f',\n"{key}": [\n' + ",\n".join(map(line, rows)) + "\n]")
    f.write("\n}\n")
