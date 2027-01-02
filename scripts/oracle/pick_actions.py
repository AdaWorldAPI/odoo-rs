"""Makes the fixture of crates/od-invoice/tests/transcript.rs anew.

usage: pick_actions.py <fixture.ndjson.gz> <record>...

A record is what `od-edit --record` wrote in a run whose tables Odoo's equal. The
fixture gets the first action of each kind and outcome: what was done to which
values, or the message of the refusal, by the superuser and by another user.
"""
import gzip
import json
import re
import sys


def kind(step):
    """What tells an action from others that ask the same of the rules."""
    first, *rest = step["action"]
    name = first if isinstance(first, str) else "create" if isinstance(first, dict) else "write"
    if step["answer"].startswith("refused"):
        return name, re.sub(r"[\d.,/]+|\S*[A-Z]{4}\S*", "", step["answer"])[:90]
    values = next((v for v in rest if isinstance(v, dict)), {})
    if name == "create":
        return name, values.get("move_type", "entry")
    if name == "form":
        # One new move of a type, and one that was there, and the same of each other model.
        return name, rest[0].get("type") or rest[0]["model"], "id" in rest[0]
    commands = rest[1] if name == "write" else []
    of_lines = [(what, *sorted(vals[-1] if what == "update" else ())) for what, *vals in commands]
    return name, *sorted(values), *of_lines[:1], *(v for v in rest if isinstance(v, str))


fixture, *records = sys.argv[1:]
picked = {}
for record in records:
    for line in open(record):
        step = json.loads(line)
        # A payment has many values, of which one is enough.
        key = kind(step)[:2] if step["action"][0] in ("pay", "payment", "reverse") else kind(step)
        # Who is no superuser is asked whether they may, which is more questions.
        picked.setdefault((step["user"] == 1, *key), step)
with gzip.GzipFile(fixture, "wb", 9, mtime=0) as out:
    out.write("".join(json.dumps(step) + "\n" for step in picked.values()).encode())
print(len(picked), "actions")
