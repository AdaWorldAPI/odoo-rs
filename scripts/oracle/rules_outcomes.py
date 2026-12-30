# `split` makes of what Odoo said a file of questions per user for `od-edit --ask`,
# `compare` compares the answers.
#
# usage: rules_outcomes.py split|compare <what Odoo said> <directory>
import collections
import json
import pathlib
import re
import sys

what, said, work = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
by_user = collections.defaultdict(list)
for line in open(said):
    user, company, model, ids = json.loads(line)
    by_user[user].append((company, model, ids))
if what == "split":
    for user, asked in by_user.items():
        lines = [
            json.dumps([f"{model}.search", [], {"domain": []}, {"company": company, "context": {}}])
            for company, model, _ in asked
        ]
        (work / f"user_{user}.ndjson").write_text("\n".join(lines) + "\n")
    sys.exit()

counts, reasons, wrong = collections.Counter(), collections.Counter(), 0
for user, asked in by_user.items():
    answers = [json.loads(line) for line in open(work / f"rust_{user}.ndjson")]
    if len(answers) != len(asked):
        print(f"user {user}: {len(asked)} questions, {len(answers)} answers")
        wrong += 1
    for (company, model, ids), (_, _, answer) in zip(asked, answers):
        kind, text = answer[0], answer[1]
        if kind == "unsupported":
            counts["not answered"] += 1
            reasons[re.sub(r"\d+", "#", text)[:160]] += 1
            continue
        if kind == "raised":
            ours = text.rsplit(".", 1)[-1]
        else:
            ours = [int(n) for n in re.findall(r"\d+", text[text.index("(") :])]
        if ours != ids:
            wrong += 1
            print(f"user {user}, company {company}, {model}:\n  Odoo {str(ids)[:300]}\n  here {str(ours)[:300]}")
            continue
        counts["refused alike" if kind == "raised" else "found alike"] += 1
        if kind != "raised":
            counts["records"] += len(ids)
    counts["near " + (work / f"near_{user}").read_text().strip().splitlines()[-1]] += 1
for text, count in sorted(counts.items()):
    print(f"{count:7} {text}")
for reason, count in reasons.most_common(20):
    print(f"        {count} not answered: {reason}")
print(f"{wrong} differences")
sys.exit(1 if wrong or not counts["found alike"] else 0)
