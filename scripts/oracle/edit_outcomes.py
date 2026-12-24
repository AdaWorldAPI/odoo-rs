"""Whether od-edit made what Odoo made and refused what Odoo refused.

usage: edit_outcomes.py <edits.ndjson> <output of od-edit>

An edit that Odoo refused has its message as the last item. Exits 1 on a
difference.
"""
import collections
import json
import sys

edits, lines = (open(path).read().splitlines() for path in sys.argv[1:3])
assert len(edits) == len(lines), f"{len(edits)} edits, {len(lines)} answers"
counts, wrong = collections.Counter(), 0
for edit, line in zip(map(json.loads, edits), lines):
    _, answer = line.split("\t", 1)
    posting, step = edit[0] == "post", isinstance(edit[0], str)
    if len(edit) == (2 if step else 3):
        fits = answer == ("posted" if posting else "done") if step else answer in ("edited", "created")
        answer = edit[0] if answer == "done" else answer
        counts[answer if fits else "wrongly refused"] += 1
    else:
        # od-posting names the rule, not Odoo's message.
        fits = answer.startswith("refused: ") and (posting or edit[-1].replace("\n", " | ") in answer)
        counts[f"refused: {edit[-1]}" if fits else "wrongly made or for another reason"] += 1
    if not fits:
        wrong += 1
        print("  DIFFERENT ", json.dumps(edit), "->", answer)
for what, count in counts.most_common():
    print(f"{count:7} {what}")
sys.exit(1 if wrong else 0)
