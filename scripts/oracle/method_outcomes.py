"""Compare what methods gave in Odoo and here, for method_parity.sh. Exits 1 on
a difference. Counted and named, but none, are what is not supported here and
the methods that an installed addon outside the slice defines as well.

usage: method_outcomes.py <odoo.toml> <where Odoo defines them> <what Odoo gave>
                          <what od-edit gave>
"""
import base64
import collections
import json
import os
import re
import sys
import time
import tomllib

config, defined, *paths = sys.argv[1:]
compiled = {m["name"] for m in tomllib.load(open(config, "rb"))["slice"]["modules"]}
foreign = {name: sorted(set(of) - compiled) for name, of in json.load(open(defined)).items()}
odoo, here = ([json.loads(line) for line in open(path)] for path in paths)
if [o[:2] for o in odoo] != [h[:2] for h in here]:
    sys.exit(f"{len(odoo)} calls in Odoo, {len(here)} here, or in another order")
methods = collections.defaultdict(collections.Counter)
why = collections.defaultdict(collections.Counter)
by = collections.defaultdict(set)
# A random text is another one each time.
UUID = re.compile(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}")
# When a row was written, which the database says of one that it refuses.
NOW = re.compile(r"\d{4}-\d\d-\d\d \d\d:\d\d:\d\d\.\d+")
# Of a function only its own name: Odoo says where in memory it is.
FUNCTION = re.compile(r"<function (?:[\w.]|<locals>)*?(\w+|<lambda>)(?: at 0x[0-9a-f]+)?>")
# What lets somebody sign up has in it until when, counted from the call, and is
# signed with that.
TOKEN = re.compile(r"(?<=auth_signup_token=)[\w-]+")


def signup(match):
    token = base64.urlsafe_b64decode(match[0] + "==")
    left = int.from_bytes(token[1:9], "little") - time.time()
    # Six days, unless the database says otherwise: both sides were just asked.
    return f"<token for {round(left / 86400)} days: {token[41:].decode()}>"


# The link of a customer is signed with the token of the move. Where each side
# drew its own, the signatures differ as well.
SIGNED = re.compile(r"(?<=&hash=)[0-9a-f]{64}")
for (name, ids, theirs, through, given, on), (_, _, ours) in zip(odoo, here):
    if UUID.findall(theirs[1]) != UUID.findall(ours[1]):
        theirs, ours = ([SIGNED.sub("<signed>", text) for text in said] for said in (theirs, ours))
    theirs, ours = ([NOW.sub("<now>", FUNCTION.sub(r"<function \1>", UUID.sub("<uuid>", TOKEN.sub(signup, text)))) for text in said] for said in (theirs, ours))
    # Here such an error may also be a gap, so it is called unsupported, with
    # where it was raised. It is none when Odoo raises the same.
    if ours[0] == "unsupported" and theirs[0] == "raised" and ours[1].split("\n  in ")[0].rstrip() == ": ".join(theirs[1:]).rstrip():
        ours = theirs
    # An error that Odoo raised in an addon that is not compiled is that addon's.
    others = sorted(set(foreign[name]) | (set(through) - compiled if theirs != ours else set()))
    if ours[0] == "unsupported":
        methods[name]["unsupported"] += 1
        why[name][ours[1].split("|")[0].strip()[:150]] += 1
    elif others:
        methods[name]["overridden"] += 1
        by[name].update(others)
    elif ours == theirs:
        methods[name]["same"] += 1
    else:
        methods[name]["different"] += 1
        both = [json.dumps(said, ensure_ascii=False) for said in (theirs, ours)]
        # From a little before where they part.
        at = max(0, len(os.path.commonprefix(both)) - 200)
        print(f"DIFFERENT {name}{tuple(ids) or on} {json.dumps(given)[:300] if given else ''}\n  Odoo {both[0][at : at + 600]}\n  here {both[1][at : at + 600]}")
total = sum(methods.values(), collections.Counter())
for name, reasons in sorted(why.items()):
    print(f"UNSUPPORTED {name} {sum(reasons.values())}: {reasons.most_common(1)[0][0]}")
for name in sorted(n for n, c in methods.items() if c["overridden"]):
    print(f"OVERRIDDEN {name} {', '.join(sorted(by[name]))}")
always = [n for n, c in methods.items() if set(c) == {"same"}]
print(f"{len(odoo)} calls of {len(methods)} methods: {dict(total)}; {len(always)} methods the same on every move")
sys.exit(1 if total["different"] else 0)
