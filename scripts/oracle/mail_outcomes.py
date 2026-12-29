"""Compare the mails or the electronic invoices of the moves that Odoo and od-edit
made, for document_parity.sh. Exits 1 when one differs, or when none is the same.

usage: mail_outcomes.py <asked> <of Odoo> <of od-edit>
"""
import collections
import json
import sys

counts, reasons = collections.defaultdict(collections.Counter), collections.Counter()
languages = set()
for asked, odoo, rust in zip(*map(open, sys.argv[1:]), strict=True):
    name, _, given, on = json.loads(asked)
    model, method = name.rsplit(".", 1)
    what = given.get("field") or (model if method == "_export_invoice" else method)
    languages.add(on["context"].get("lang") or None)
    odoo, (_, _, (said, *rest)) = json.loads(odoo), json.loads(rust)
    if said == "unsupported" and odoo is not None:
        counts[what]["unsupported"] += 1
        reasons[f"{what}: {rest[0].splitlines()[0]}"] += 1
        continue
    ours = rest[0] if said == "gave" else None
    if ours == odoo or odoo is None and said != "gave":
        counts[what]["same" if ours is not None else "refused by both"] += 1
        continue
    counts[what]["different"] += 1
    if counts[what]["different"] <= 3:
        print(f"DIFFERENT {what} {json.dumps(given)[:200]} {on}")
        if ours is None or odoo is None:
            print("  one of them raised:", rest[:2], (odoo or "")[:200])
            continue
        at = next((i for i, (a, b) in enumerate(zip(odoo, ours)) if a != b), min(len(odoo), len(ours)))
        for side, text in (("odoo", odoo), ("rust", ours)):
            print(f"  {side}: {text[max(0, at - 80):at + 120]!r}")
for reason, count in reasons.most_common():
    print(f"UNSUPPORTED {count}: {reason}")
for what, of in counts.items():
    print(f"{what}:", ", ".join(f"{n} {how}" for how, n in of.most_common()))
among = f" in {len(languages - {None})} languages" if languages != {None} else ""
total = sum(counts.values(), collections.Counter())
print(f"{sum(total.values())} answers{among}:", ", ".join(f"{n} {how}" for how, n in total.most_common()))
sys.exit(bool(total["different"]) or not total["same"])
