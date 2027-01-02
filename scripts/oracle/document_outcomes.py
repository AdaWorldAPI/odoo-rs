"""Compare the documents that Odoo and od-edit gave, for document_parity.sh.
Exits 1 when one differs, or when none is the same.

usage: document_outcomes.py <asked> <of Odoo> <of od-edit>
"""
import ast
import collections
import json
import re
import sys


def plain(html):
    """Without when the files of the server were changed."""
    return re.sub(r"(/web/assets/)\w+/", r"\1", html)


counts, reasons = collections.Counter(), collections.Counter()
for asked, odoo, rust in zip(*map(open, sys.argv[1:]), strict=True):
    _, _, given, _ = json.loads(asked)
    what = f"{given['report_ref']} {given['docids'][0]}, {given['data']['dict']}"
    odoo, (_, _, (said, *rest)) = json.loads(odoo), json.loads(rust)
    if said == "unsupported":
        counts["unsupported"] += 1
        reasons[rest[0].splitlines()[0]] += 1
        continue
    # What the call gave as Python shows it: the document and its kind.
    ours = plain(ast.literal_eval(rest[0])[0].decode()) if said == "gave" else None
    theirs = odoo and plain(odoo)
    if ours == theirs:
        counts["same" if ours else "refused by both"] += 1
        continue
    counts["different"] += 1
    if counts["different"] <= 5:
        print(f"DIFFERENT {what}")
        if ours is None or theirs is None:
            print("  one of them raised:", rest[:2])
            continue
        at = next((i for i, (a, b) in enumerate(zip(theirs, ours)) if a != b), min(len(theirs), len(ours)))
        for name, html in (("odoo", theirs), ("rust", ours)):
            print(f"  {name}: {html[max(0, at - 80):at + 120]!r}")
for reason, count in reasons.most_common():
    print(f"UNSUPPORTED {count}: {reason}")
print(f"{sum(counts.values())} documents:", ", ".join(f"{n} {what}" for what, n in counts.most_common()))
sys.exit(bool(counts["different"]) or not counts["same"])
