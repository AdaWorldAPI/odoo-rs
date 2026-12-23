#!/usr/bin/env python3
"""Compares two databases after Odoo and od-posting posted the same plan.

usage: posting_compare.py <odoo db> <rust db> <plan> <odoo results> <rust results>

Connection parameters come from the PG* environment. The exit status is 1 when
the two disagree in anything but the listed exceptions.
"""
import collections
import json
import sys

import psycopg2

# Odoo's chatter, which od-posting does not write; and when a row was written.
IGNORED_TABLES = {"mail_message", "mail_tracking_value", "mail_notification", "mail_mail"}
IGNORED_COLUMNS = {"write_date", "create_date"}


def tables(db):
    cr = psycopg2.connect(dbname=db).cursor()
    cr.execute("SELECT table_name FROM information_schema.tables WHERE table_schema = 'public' AND table_type = 'BASE TABLE'")
    out = {}
    for (table,) in cr.fetchall():
        cr.execute(f'SELECT to_jsonb(t) FROM "{table}" t')
        out[table] = {r.get("id", json.dumps(r, sort_keys=True)): r for (r,) in cr.fetchall()}
    return out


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

    a, b = tables(odoo_db), tables(rust_db)
    rows = 0
    for table in sorted(a.keys() - IGNORED_TABLES):
        A, B = a[table], b[table]
        for key in sorted(A.keys() | B.keys(), key=str):
            rows += 1
            if key not in A or key not in B:
                bad.append(f"{table} {key}: only in {'Odoo' if key in A else 'od-posting'}")
                continue
            for column in A[key]:
                if column not in IGNORED_COLUMNS and A[key][column] != B[key][column]:
                    bad.append(f"{table} {key} {column}: Odoo {A[key][column]!r}, od-posting {B[key][column]!r}")
    print(f"{dict(counts)}; {rows} rows compared in {len(a.keys() - IGNORED_TABLES)} tables; {len(bad)} differences")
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
