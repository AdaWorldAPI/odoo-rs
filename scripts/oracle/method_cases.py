"""What to call for method_parity.sh: every method of a move that `odoo.toml`
names and that needs no argument, on one move of each type and state.

usage: method_cases.py <odoo.toml> <account_move.py> <moves, an id per line>
"""
import ast
import json
import sys
import tomllib

config, source, moves = sys.argv[1:]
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


for name in filter(is_asked, named):
    for move in open(moves):
        print(json.dumps([name, [int(move)]]))
