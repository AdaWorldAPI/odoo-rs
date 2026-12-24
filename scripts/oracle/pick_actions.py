"""Makes the fixture of crates/od-invoice/tests/transcript.rs anew.

usage: pick_actions.py <fixture.ndjson.gz> <record>...

A record is what `od-edit --record` wrote in a run whose tables Odoo's equal. The
actions of the fixture are taken from them, each from the first that has it, and
from `<record>:<line>` that line too.
"""
import gzip
import json
import sys

fixture, *records = sys.argv[1:]
runs, more = [], []
for record in records:
    path, _, line = record.partition(":")
    runs.append([json.loads(step) for step in open(path)])
    if line:
        more.append(runs[-1][int(line) - 1])
picked = []
for old in map(json.loads, gzip.open(fixture, "rt")):
    same = [step for run in runs for step in run if step["action"] == old["action"] and not any(step is one for one in picked)]
    assert same, f"no record has {old['action']}"
    picked.append(same[0])
picked += [step for step in more if not any(step is one for one in picked)]
with gzip.GzipFile(fixture, "wb", 9, mtime=0) as out:
    out.write("".join(json.dumps(step) + "\n" for step in picked).encode())
print(len(picked), "actions")
