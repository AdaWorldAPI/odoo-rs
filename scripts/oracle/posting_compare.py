#!/usr/bin/env python3
"""Compares two databases after Odoo and od-posting posted the same plan.

usage: posting_compare.py <odoo db> <rust db> <plan> <odoo results> <rust results>

Connection parameters come from the PG* environment. The exit status is 1 when
the two disagree in anything but the listed exceptions.
"""
import collections
import json
import sys

from tables import differences

def main():
    odoo_db, rust_db, plan, odoo_log, rust_log = sys.argv[1:]
    odoo = [json.loads(line[7:]) for line in open(odoo_log) if line.startswith("RESULT ")]
    rust = rust_results(rust_log)
    plan = json.load(open(plan))
    known = [label.startswith("unsupported: ") for label, _ in plan]
    assert len(odoo) == known.count(False) and len(rust) == len(plan), (len(odoo), len(plan), len(rust))

    counts, bad, odoo = collections.Counter(), [], iter(odoo)
    for (label, ids), unsupported, (kind, text) in zip(plan, known, rust):
        o = None if unsupported else next(odoo)
        want = "unsupported" if unsupported else "posted" if o["ok"] else "refused"
        if kind != want:
            bad.append(f"{label} {ids}: expected {want}, od-posting {kind} {text}, Odoo {o}")
            continue
        counts[kind] += 1
        if kind != "posted":
            print(f"  {kind:12} {label}: {text}" + (f"  (Odoo: {o['message'].splitlines()[0][:90]})" if o else ""))

    rows, count, different = differences(odoo_db, rust_db)
    bad += different
    print(f"{dict(counts)}; {rows} rows compared in {count} tables; {len(bad)} differences")
    for line in bad[:80]:
        print("  DIFFERENT ", line)
    return 1 if bad else 0


def rust_results(path):
    """One (kind, text) per batch; the batches are separated by blank lines."""
    out = []
    for block in open(path).read().strip("\n").split("\n\n"):
        fields = [line.split("\t", 2) for line in block.splitlines()]
        out.append((fields[0][1], ", ".join(f[2] for f in fields)))
    return out


sys.exit(main())
