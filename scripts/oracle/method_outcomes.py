"""Compare what methods gave in Odoo and here, for method_parity.sh. Exits 1 on
a difference. Counted and named, but none, are what is not supported here and
the methods that an installed addon outside the slice defines as well.

usage: method_outcomes.py <odoo.toml> <where Odoo defines them> <what Odoo gave>
                          <what od-edit gave>
"""
import collections
import json
import sys
import tomllib

config, defined, *paths = sys.argv[1:]
compiled = {m["name"] for m in tomllib.load(open(config, "rb"))["slice"]["modules"]}
foreign = {name: sorted(set(of) - compiled) for name, of in json.load(open(defined)).items()}
odoo, here = ([json.loads(line) for line in open(path)] for path in paths)
if [o[:2] for o in odoo] != [h[:2] for h in here]:
    sys.exit(f"{len(odoo)} calls in Odoo, {len(here)} here, or in another order")
methods = collections.defaultdict(collections.Counter)
why = collections.defaultdict(collections.Counter)
for (name, ids, theirs), (_, _, ours) in zip(odoo, here):
    if ours[0] == "unsupported":
        methods[name]["unsupported"] += 1
        why[name][ours[1].split("|")[0].strip()[:150]] += 1
    elif foreign[name]:
        methods[name]["overridden"] += 1
    elif ours == theirs:
        methods[name]["same"] += 1
    else:
        methods[name]["different"] += 1
        print(f"DIFFERENT {name}{tuple(ids)}\n  Odoo {json.dumps(theirs, ensure_ascii=False)[:600]}\n  here {json.dumps(ours, ensure_ascii=False)[:600]}")
total = sum(methods.values(), collections.Counter())
for name, reasons in sorted(why.items()):
    print(f"UNSUPPORTED {name} {sum(reasons.values())}: {reasons.most_common(1)[0][0]}")
for name in sorted(n for n, c in methods.items() if c["overridden"]):
    print(f"OVERRIDDEN {name} {', '.join(foreign[name])}")
always = [n for n, c in methods.items() if set(c) == {"same"}]
print(f"{len(odoo)} calls of {len(methods)} methods: {dict(total)}; {len(always)} methods the same on every move")
sys.exit(1 if total["different"] else 0)
