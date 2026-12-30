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

IGNORED_TABLES = set()
# When a row was written.
IGNORED_COLUMNS = {"write_date", "create_date"}
# What a message is known by among mail servers, which has a random number, the
# time and the name of the machine in it, and the time that it was said at.
IGNORED_OF = {"mail_message": {"message_id", "date"}}
# When a process said that something changed. That it did is compared.
SIGNALS = ("registry", "default", "assets", "stable", "templates", "routing", "groups")
IGNORED_OF |= {f"orm_signaling_{name}": {"date"} for name in SIGNALS}


def tied(moves):
    """The entries that share a number, as drafts and cancelled ones can. Odoo
    asks for the neighbours of an entry with `ORDER BY sequence_number LIMIT 2`:
    which of these it gets, and marks as the end of a gap, is up to PostgreSQL.
    Nor are as many of them marked: the one that it gets may be marked already,
    or be a second one. Odoo itself differs in this between two runs. Whether
    the entry right after them ends a gap depends on whether the one that Odoo gets
    is posted, so where some are and some are not, it is given too. Of each: those
    that share the number, those after them, and those that may only have been marked
    once, when some were posted: they differ between unmarked and never marked."""
    out = collections.defaultdict(lambda: collections.defaultdict(list))
    for move in moves.values():
        out[move["journal_id"], move["sequence_prefix"]][move["sequence_number"]].append(move["id"])
    found = []
    for numbers in out.values():
        order = sorted(numbers, key=lambda number: (number is None, number))
        for at, number in enumerate(order):
            if len(numbers[number]) > 1:
                ids = sorted(numbers[number])
                some = len({moves[i]["state"] == "posted" for i in ids}) > 1
                # Without a number there is nothing after it.
                after = [i for n in (order[at + 1:at + 2] if number else []) for i in numbers[n]]
                found.append((ids, after if some else [], [] if some else after))
    return found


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
        # They share a number on both sides.
        same = tied(A) if table == "account_move" else []
        both = tied(B) if same else []
        both = [ids for ids, *_ in both]
        once = {i for ids, _, after in same if ids in both for i in after}
        same = {i for ids, after, _ in same if ids in both for i in ids + after}
        for key in sorted(A.keys() | B.keys(), key=str):
            rows += 1
            if key not in A or key not in B:
                bad.append(f"{table} {key}: only in {'Odoo' if key in A else 'Rust'}")
                continue
            for column in A[key]:
                if column == "made_sequence_gap" and (key in same or key in once and not A[key][column] and not B[key][column]):
                    if A[key][column] != B[key][column]:
                        print(f"  not compared: {table} {key} {column}, which shares its number or is after such")
                    continue
                if column in IGNORED_OF.get(table, ()):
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
