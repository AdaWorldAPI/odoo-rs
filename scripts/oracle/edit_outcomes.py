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
    # The ids of what was made come after a tab; a message may have tabs.
    answer = "done" if line.startswith("done\t") else line
    step = edit[0] if isinstance(edit[0], str) else "create" if isinstance(edit[0], dict) else "write"
    if len(edit) == {"reverse": 4, "create": 3, "write": 3, "pay": 3, "send": 3, "payment": 3, "bank": 4, "press": 3, "form": 3}.get(step, 2) or step == "press" and isinstance(edit[-1], (dict, list)):
        fits = answer == "done"
        counts[step if fits else "wrongly refused"] += 1
    elif edit[-1] is None:
        # Odoo itself fails there.
        fits = answer != "done"
        counts["neither does it" if fits else "wrongly made where Odoo fails"] += 1
    else:
        # `_post` collects its messages in a set of strings, whose order is
        # another in every run of Python.
        said = answer.removeprefix("refused: ").split(" | ")
        # Where it was raised comes after it.
        said = [line for line in said if not line.startswith("  in ")]
        said[0] = said[0].split(": ", 1)[-1] if said[0].startswith("odoo.exceptions.") else said[0]
        wanted = edit[-1].split("\n")
        fits = answer.startswith("refused: ") and sorted(said) == sorted(wanted)
        counts[f"refused: {edit[-1]}" if fits else "wrongly made or for another reason"] += 1
    if not fits:
        wrong += 1
        print("  DIFFERENT ", json.dumps(edit), "->", answer)
for what, count in counts.most_common():
    print(f"{count:7} {what}")
sys.exit(1 if wrong else 0)
