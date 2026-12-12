#!/usr/bin/env python3
# /// script
# requires-python = ">=3.9"
# dependencies = []
# ///
"""Derive the class proposer's oracle trace from the erp-rs posting observations.

Usage: python3 scripts/oracle_from_erp_rs.py /path/to/erp-rs > data/account_move.posting.oracle.json

The erp-rs recorder (oracle/odoo/record.py) ran each scenario on Odoo 19.0 at
9cd6f090 and recorded, after every step, a snapshot of each journal entry:
state, lines, debit, credit and numbered. This script turns every pair of
consecutive snapshots of one entry into one case listing, per observed
account.move field, whether its value changed.

Only snapshot keys that read an account.move field are mapped:

- state    -> state   (record.py reads move.state)
- numbered -> name    (record.py reads bool(move.name and move.name != "/"):
                       a change of numbered implies a change of name, but name
                       can change without numbered changing, so a case where
                       numbered did not change lists name as unchanged only in
                       that coarse sense; the mapping is recorded as "derived")

lines, debit and credit are aggregates over line_ids, not fields of
account.move, and are not mapped. The first snapshot of an entry has no
predecessor and gives no case.
"""
import hashlib
import json
import subprocess
import sys
from pathlib import Path

FILES = [
    "fixtures/odoo/posting.observed.json",
    "fixtures/odoo/posting-challenge.observed.json",
]
MAPPED = {"state": "state", "numbered": "name"}


def main() -> None:
    root = Path(sys.argv[1])
    commit = subprocess.run(
        ["git", "-C", str(root), "rev-parse", "HEAD"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    cases = []
    sources = []
    odoo_commits = set()
    for rel in FILES:
        raw = (root / rel).read_bytes()
        observed = json.loads(raw)
        odoo_commits.add(observed["provenance"]["source_commit"])
        sources.append(
            {
                "file": rel,
                "sha256": hashlib.sha256(raw).hexdigest(),
                "kind": observed["provenance"]["kind"],
            }
        )
        for case in observed["cases"]:
            previous = {}
            for at, step in enumerate(case["steps"]):
                for move, snap in sorted(step.get("state", {}).items()):
                    before = previous.get(move)
                    if before is not None:
                        cases.append(
                            {
                                "contract": "account_move",
                                "name": f"{rel}#{case['id']}/{move}/step{at}",
                                "changed": {
                                    field: before[key] != snap[key]
                                    for key, field in sorted(MAPPED.items())
                                    if key in before and key in snap
                                },
                            }
                        )
                    previous[move] = snap
    if len(odoo_commits) != 1:
        raise SystemExit(f"observations name more than one Odoo commit: {odoo_commits}")
    trace = {
        "provenance": {
            "kind": "DERIVED_FROM_OBSERVED",
            "erp_rs_commit": commit,
            "odoo_commit": odoo_commits.pop(),
            "sources": sources,
            "mapping": {
                "state": {"field": "state", "kind": "direct"},
                "numbered": {"field": "name", "kind": "derived"},
            },
            "unmapped": ["credit", "debit", "lines"],
            "script": "scripts/oracle_from_erp_rs.py",
        },
        "cases": cases,
    }
    json.dump(trace, sys.stdout, indent=2, sort_keys=True)
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()
