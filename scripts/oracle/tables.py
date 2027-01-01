"""Every table of two databases, compared row by row.

Numbers are compared by value: 1.50 is 1.5, and nothing else is.

usage: tables.py <odoo db> <rust db>

Connection parameters come from the PG* environment. The exit status is 1 when
the two differ.

With TABLES_FILES, the directory of the filestores by database, the files of two rows
that have others are compared by what is in them: a PDF by what it says of itself and by
the files in it, and an electronic invoice without the PDF in it.
"""
import ast
import collections
import hashlib
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
from decimal import Decimal

import psycopg2

from links import SIGNED, TOKEN, signup

IGNORED_TABLES = set()
# When a row was written.
IGNORED_COLUMNS = {"write_date", "create_date"}
# What a message is known by among mail servers, which has a random number, the
# time and the name of the machine in it, and the time that it was said at.
IGNORED_OF = {"mail_message": {"message_id", "date"}}
# When a process said that something changed. That it did is compared.
SIGNALS = ("registry", "default", "assets", "stable", "templates", "routing", "groups")
IGNORED_OF |= {f"orm_signaling_{name}": {"date"} for name in SIGNALS}


FILES = os.environ.get("TABLES_FILES")
# What Odoo knows of the contents of a file.
OF_CONTENTS = {"store_fname", "db_datas", "checksum", "file_size"}
EMBEDDED = re.compile(rb'(<cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf"[^>]*>)[^<]*')


def stored(db, row):
    """The file of a row, which must be there and be what the row says."""
    if row["store_fname"]:
        content = pathlib.Path(FILES, db, row["store_fname"]).read_bytes()
    else:
        content = bytes.fromhex((row["db_datas"] or r"\x")[2:])
    assert len(content) == row["file_size"] and hashlib.sha1(content).hexdigest() == row["checksum"], row["id"]
    return content


def within(db, row):
    """What is compared of a file, by what it is."""
    content = stored(db, row)
    if row["mimetype"] != "application/pdf":
        return {"content": EMBEDDED.sub(rb"\1", content)}
    with tempfile.NamedTemporaryFile(suffix=".pdf") as it:
        it.write(content)
        it.flush()
        says = subprocess.run(["pdfinfo", "-meta", it.name], capture_output=True, check=True).stdout.strip()
    # With Odoo's requirements, and only where a PDF is compared.
    from PyPDF2 import PdfReader
    names = PdfReader(io.BytesIO(content), strict=False).trailer["/Root"].get("/Names")
    return {"metadata": says} | {f"the file {name}": data for name, data in attached(names and names.get_object().get("/EmbeddedFiles"))}


def first(there, here):
    """Where two files begin to differ."""
    if there is None or here is None:
        return "only in " + ("Rust" if there is None else "Odoo")
    at = len(os.path.commonprefix([there, here]))
    return f"from {at}, after {there[max(at - 80, 0):at]!r}: Odoo {there[at:at + 160]!r}, Rust {here[at:at + 160]!r}"


def attached(tree):
    """The files of a PDF, by name."""
    tree = tree.get_object() if tree else {}
    for kid in tree.get("/Kids", ()):
        yield from attached(kid)
    all = tree.get("/Names", ())
    for name, of in zip(all[::2], all[1::2]):
        yield str(name), of.get_object()["/EF"]["/F"].get_object().get_data()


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
        rows = [json.loads(r, parse_float=Decimal) for (r,) in cr.fetchall()]
        if table == "bus_bus":
            # Whom a browser listens for has the name of the database in it.
            rows = [r | {"channel": r["channel"].replace(json.dumps(db), '"it"')} for r in rows]
        if table == "mail_notification":
            # When one was read. That it was is compared.
            rows = [r | {"read_date": r["read_date"] and "read"} for r in rows]
        out[table] = {r.get("id", json.dumps(r, sort_keys=True, default=str)): r for r in rows}
    # The messages before one are named to a mail server by what is random in them.
    named = {m["message_id"]: f"<message {m['id']}>" for m in out.get("mail_message", {}).values()}
    for mail in out.get("mail_mail", {}).values():
        mail["references"] = mail["references"] and " ".join(named.get(name, name) for name in mail["references"].split())
        if mail["headers"] and "X-Msg-To-Add" in mail["headers"]:
            # Odoo asks for whom a message goes to without an order, so PostgreSQL has one.
            headers = ast.literal_eval(mail["headers"])
            headers["X-Msg-To-Add"] = sorted(re.split(r",(?=\"|[^\s,]+@)", headers["X-Msg-To-Add"]))
            mail["headers"] = repr(headers)
        mail["body_html"] = mail["body_html"] and SIGNED.sub("<signed>", TOKEN.sub(signup, mail["body_html"]))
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
            same_file = False
            kept_alike = table == "ir_attachment" and bool(A[key]["store_fname"]) == bool(B[key]["store_fname"])
            if FILES and kept_alike and A[key]["checksum"] and A[key]["checksum"] == B[key]["checksum"]:
                # Odoo's can be missing from the copy of a filestore: then nobody wrote it here.
                try:
                    there = stored(odoo_db, A[key])
                except FileNotFoundError:
                    there = None
                try:
                    here = stored(rust_db, B[key])
                except FileNotFoundError:
                    here = None
                if there != here:
                    bad.append(f"{table} {key}: " + first(there, here))
            if FILES and kept_alike and A[key]["checksum"] != B[key]["checksum"] and A[key]["checksum"] and B[key]["checksum"]:
                there, here = within(odoo_db, A[key]), within(rust_db, B[key])
                # What is said is compared part by part.
                same_file = True
                bad += [f"{table} {key} {of}: {first(there.get(of), here.get(of))}" for of in sorted(there.keys() | here.keys()) if there.get(of) != here.get(of)]
            for column in A[key]:
                if same_file and column in OF_CONTENTS:
                    continue
                if column == "made_sequence_gap" and (key in same or key in once and not A[key][column] and not B[key][column]):
                    if A[key][column] != B[key][column]:
                        print(f"  not compared: {table} {key} {column}, which shares its number or is after such")
                    continue
                if column in IGNORED_OF.get(table, ()):
                    continue
                if column not in IGNORED_COLUMNS and A[key][column] != B[key][column]:
                    there, here = A[key][column], B[key][column]
                    long = all(isinstance(of, str) and len(of) > 200 for of in (there, here))
                    bad.append(f"{table} {key} {column}: " + (first(there, here) if long else f"Odoo {there!r}, Rust {here!r}"))
    return rows, len(a.keys() - IGNORED_TABLES), bad


if __name__ == "__main__":
    rows, count, bad = differences(*sys.argv[1:])
    print(f"{rows} rows compared in {count} tables; {len(bad)} differences")
    for line in bad[:80]:
        print("  DIFFERENT ", line)
    sys.exit(1 if bad else 0)
