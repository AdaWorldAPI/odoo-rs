#!/usr/bin/env python3
# /// script
# requires-python = ">=3.9"
# dependencies = []
# ///
"""Derive the class proposer's oracle trace from the erp-rs posting observations.

Usage: python3 scripts/oracle_from_erp_rs.py /path/to/erp-rs data/account_move.posting.oracle.json

The trace is written to a temporary file beside the output and moved over it
only when generation succeeds, so a failed run keeps the existing trace.

The erp-rs recorder (oracle/odoo/record.py) ran each scenario on Odoo 19.0 at
9cd6f090 and recorded, after every step, a snapshot of each journal entry:
state, lines, debit, credit and numbered. This script turns every pair of
consecutive snapshots of one entry into one case listing, per observed
account.move field, whether its value changed.

Only snapshot keys that read an account.move field are mapped:

- state    -> state   (record.py reads move.state)
- numbered -> name    (record.py reads bool(move.name and move.name != "/").
                       A flip of numbered implies a change of name, so such a
                       case lists name as changed. name can change without
                       numbered changing (INV/1 -> INV/2), so a case where
                       numbered did not flip does not list name at all: the
                       recording cannot say whether it changed. The mapping is
                       recorded as "derived".)

lines, debit and credit are aggregates over line_ids, not fields of
account.move, and are not mapped. The first snapshot of an entry has no
predecessor and gives no case.

The fixtures are read from the erp-rs commit the trace records (git show
<commit>:<path>), and a working-tree file that differs from that blob is
rejected, so the recorded commit reproduces the trace.
"""
import hashlib
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

FILES = [
    "fixtures/odoo/posting.observed.json",
    "fixtures/odoo/posting-challenge.observed.json",
]


def changed(before: dict, after: dict) -> dict:
    """The observed account.move fields that changed between two snapshots."""
    out = {}
    if "state" in before and "state" in after:
        out["state"] = before["state"] != after["state"]
    if "numbered" in before and "numbered" in after and before["numbered"] != after["numbered"]:
        out["name"] = True
    return out


def main() -> None:
    root = Path(sys.argv[1])
    output = Path(sys.argv[2])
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
        raw = subprocess.run(
            ["git", "-C", str(root), "show", f"{commit}:{rel}"],
            check=True,
            capture_output=True,
        ).stdout
        if (root / rel).read_bytes() != raw:
            raise SystemExit(f"{rel} differs from its blob at {commit}; commit or restore it")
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
                                "changed": changed(before, snap),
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
                "numbered": {
                    "field": "name",
                    "kind": "derived",
                    "rule": "name is listed as changed when numbered flips and is not listed otherwise",
                },
            },
            "unmapped": ["credit", "debit", "lines"],
            "script": "scripts/oracle_from_erp_rs.py",
        },
        "cases": cases,
    }
    fd, tmp = tempfile.mkstemp(dir=output.parent, prefix=output.name, suffix=".tmp")
    try:
        with os.fdopen(fd, "w") as out:
            json.dump(trace, out, indent=2, sort_keys=True)
            out.write("\n")
        os.replace(tmp, output)
    except BaseException:
        os.unlink(tmp)
        raise


if __name__ == "__main__":
    main()
