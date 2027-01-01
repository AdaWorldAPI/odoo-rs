"""What to call for method_parity.sh: every method of a move that `odoo.toml`
names, on one move of each type and state. One that needs arguments is called
with those of method_arguments.toml. What that has under `new` is called on no
move, for the type and in the company of each of these.

usage: method_cases.py <odoo.toml> <account_move.py> <moves, an id per line>
"""
import ast
import json
import os
import re
import sys
import tomllib

config, source, moves = sys.argv[1:]
given = tomllib.load(open(os.path.join(os.path.dirname(__file__), "method_arguments.toml"), "rb"))
new = given.pop("new")
named = [root.rsplit(".", 1)[1] for root in tomllib.load(open(config, "rb"))["slice"]["named"]]
defined = {}
for node in ast.parse(open(source).read()).body:
    if isinstance(node, ast.ClassDef):
        defined.update({f.name: f for f in node.body if isinstance(f, ast.FunctionDef)})


def is_asked(name):
    f = defined.get(name)
    if f is None:
        return False
    # A `with` block needs something in it.
    if any("contextmanager" in ast.unparse(d) for d in f.decorator_list):
        return False
    is_static = any(ast.unparse(d) == "staticmethod" for d in f.decorator_list)
    return len(f.args.args) - len(f.args.defaults) <= (0 if is_static else 1)


# Another that is named may call one that has arguments, which is then compiled as well.
with open(os.path.join(os.path.dirname(config), "crates/od-generated/src/lib.rs")) as f:
    compiled = re.findall(r'Method \{ model: "account\.move", name: "(\w+)"', f.read())
named += sorted((given.keys() | new.keys()) & set(compiled) - set(named))
unknown = (given.keys() | new.keys()) - set(named)
assert not unknown, f"not compiled: {sorted(unknown)}"
for name in named:
    for keywords in given.get(name, ["dict()"] if is_asked(name) else []):
        for move in open(moves):
            print(json.dumps([name, [int(move)], keywords, None]))
    for keywords in new.get(name, []):
        for move in open(moves):
            print(json.dumps([name, [], keywords, int(move)]))
