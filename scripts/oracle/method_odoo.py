# Calls methods of moves through Odoo, each in a transaction that is taken
# back, and prints for each what it gave and what the moves and their items are
# then, after `ASKED `, and what it was called with, as `od-edit --ask` takes it.
# One on no move is called as a form for a new one is opened: in the company and
# for the type of the move that is given with it, once for each of these.
#
# Also, after `DEFINED `, the modules that each method is defined in, by name:
# one of an addon that is not compiled gives the method another meaning here.
#
# Run through `odoo-bin shell`. ASK is the file of what to call: a JSON array
# with the name, the ids, an expression for the keywords and, without ids, that
# move per line.
import json
import os

exec(open(os.path.join(os.environ["ORACLE"], "asked.py")).read())
asked = dict.fromkeys(json.loads(line)[0] for line in open(os.environ["ASK"]))
of = {name: [c.__module__ for c in type(env["account.move"]).__mro__ if name in vars(c)] for name in asked}
print("DEFINED " + json.dumps(of), flush=True)
done = set()
for line in open(os.environ["ASK"]):
    name, ids, keywords, like = json.loads(line)
    env.invalidate_all()
    moves = env["account.move"].browse(ids)
    on = None
    if like:
        like = env["account.move"].browse(like)
        on = {"company": like.company_id.id, "context": {"default_move_type": like.move_type}}
        if (known := (name, keywords, str(on))) in done:
            continue
        done.add(known)
        moves = moves.with_context(allowed_company_ids=[on["company"]], **on["context"])
    else:
        moves = moves.with_context(allowed_company_ids=moves.company_id.ids)
    asked_one(name, moves, eval(keywords, {"move": moves, "env": moves.env}), on)
