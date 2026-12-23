# Records one hash chain of a secured journal: the fields Odoo reads for each
# move and the hash it stored. Run through `odoo-bin shell` on a database that
# posting_odoo.py has posted; OUT is the file to write.
import json
import os

from odoo.tools import float_repr

moves = env["account.move"].search([("journal_id.code", "=", "HSH"), ("company_id", "=", env.company.id), ("inalterable_hash", "!=", False), ("sequence_prefix", "=", "HSH/2025/01/")], order="sequence_number")


def text(record, field):
    value = record[field]
    kind = record._fields[field].type
    if kind == "many2one":
        value = value.id
    if kind == "monetary":
        return float_repr(value, record.currency_id.decimal_places)
    return str(value)


chain = []
for move in moves:
    record = {f: text(move, f) for f in move._get_integrity_hash_fields()}
    for line in move.line_ids:
        record.update({f"line_{line.id}_{f}": text(line, f) for f in line._get_integrity_hash_fields()})
    chain.append({"record": record, "hash": move.inalterable_hash})
out = {
    "provenance": {
        "source": "odoo", "source_commit": "9cd6f090a8a21d9531c70ceec7f5c51271e24168", "source_license": "LGPL-3.0",
        "kind": "OBSERVED", "recorder": "scripts/oracle/record_hash.py", "hashes": "stored by action_post",
    },
    "chain": chain,
}
with open(os.environ["OUT"], "w") as f:
    json.dump(out, f, indent=1, sort_keys=True)
    f.write("\n")
