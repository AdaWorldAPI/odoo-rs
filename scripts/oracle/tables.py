"""Every table of two databases, compared row by row.

Numbers are compared by value: 1.50 is 1.5, and nothing else is.

usage: tables.py <odoo db> <rust db>

Connection parameters come from the PG* environment. The exit status is 1 when
the two differ.
"""
import collections
import json
import sys
from decimal import Decimal

import psycopg2

# Odoo's chatter and who follows a record, which are not written here, and when
# a row was written.
IGNORED_TABLES = {
    "mail_message", "mail_tracking_value", "mail_notification", "mail_mail", "mail_followers", "mail_followers_mail_message_subtype_rel",
}
IGNORED_COLUMNS = {"write_date", "create_date"}


def tied(moves):
    """The entries that share a number, as drafts and cancelled ones can. Odoo
    asks for the neighbours of an entry with `ORDER BY sequence_number LIMIT 2`:
    which of these it gets, and marks as the end of a gap, is up to PostgreSQL."""
    out = collections.defaultdict(list)
    for move in moves.values():
        out[move["journal_id"], move["sequence_prefix"], move["sequence_number"]].append(move["id"])
    return [ids for ids in out.values() if len(ids) > 1]


def tables(db):
    cr = psycopg2.connect(dbname=db).cursor()
    cr.execute("SELECT table_name FROM information_schema.tables WHERE table_schema = 'public' AND table_type = 'BASE TABLE'")
    out = {}
    for (table,) in cr.fetchall():
        # As text: a float would not keep every digit of a number.
        cr.execute(f'SELECT to_jsonb(t)::text FROM "{table}" t')
        out[table] = {r.get("id", json.dumps(r, sort_keys=True, default=str)): r for r in (json.loads(r, parse_float=Decimal) for (r,) in cr.fetchall())}
    return out


def differences(odoo_db, rust_db):
    """How many rows were compared, in how many tables, and what differs."""
    a, b = tables(odoo_db), tables(rust_db)
    rows, bad = 0, []
    for table in sorted(a.keys() - IGNORED_TABLES):
        A, B = a[table], b[table]
        # As many of them are marked, whichever.
        gaps = lambda rows, ids: sorted(str(rows[i]["made_sequence_gap"]) for i in ids)
        same = tied(A) if table == "account_move" else []
        same = {i for ids in same if all(i in B for i in ids) and gaps(A, ids) == gaps(B, ids) for i in ids}
        for key in sorted(A.keys() | B.keys(), key=str):
            rows += 1
            if key not in A or key not in B:
                bad.append(f"{table} {key}: only in {'Odoo' if key in A else 'Rust'}")
                continue
            for column in A[key]:
                if column == "made_sequence_gap" and key in same:
                    continue
                if column not in IGNORED_COLUMNS and A[key][column] != B[key][column]:
                    bad.append(f"{table} {key} {column}: Odoo {A[key][column]!r}, Rust {B[key][column]!r}")
    return rows, len(a.keys() - IGNORED_TABLES), bad


if __name__ == "__main__":
    rows, count, bad = differences(*sys.argv[1:])
    print(f"{rows} rows compared in {count} tables; {len(bad)} differences")
    for line in bad[:80]:
        print("  DIFFERENT ", line)
    sys.exit(1 if bad else 0)
