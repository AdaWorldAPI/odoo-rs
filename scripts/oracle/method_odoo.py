# Calls methods of moves without arguments through Odoo, each in a transaction
# that is taken back, and prints for each what it gave and what the moves and
# their items are then, after `ASKED `. The counterpart of `od-edit --ask`.
#
# Also, after `DEFINED `, the modules that each method is defined in, by name:
# one of an addon that is not compiled gives the method another meaning here.
#
# Run through `odoo-bin shell`. ASK is the file of what to call: a JSON array
# with the name and the ids per line.
import collections
import json
import os
import traceback

# All moves and their items, those that the call made among them: they have the
# same ids in both, since every sequence is set back after a call. The token of
# a move's page is random, so of that only whether there is one.
STATE = """SELECT md5(COALESCE(string_agg(row, '|' ORDER BY of, id), '')) FROM (
    SELECT 'move' AS of, id, ((to_jsonb(m) - '{create_date,write_date}'::text[]) || jsonb_build_object('access_token', access_token <> ''))::text AS row FROM account_move m
    UNION ALL
    SELECT 'line', id, (to_jsonb(l) - '{create_date,write_date}'::text[])::text FROM account_move_line l) rows"""


def sequences(before=None):
    """How far every sequence is, or those that moved set back to that."""
    env.cr.execute("SELECT string_agg(format('SELECT %L, last_value, is_called FROM %I', sequencename, sequencename), ' UNION ALL ') FROM pg_sequences WHERE schemaname = current_schema")
    env.cr.execute(env.cr.fetchone()[0])
    now = {name: state for name, *state in env.cr.fetchall()}
    for name in before or ():
        if now[name] != before[name]:
            env.cr.execute("SELECT setval(%s, %s, %s)", (name, *before[name]))
    return now


def plain(value):
    """The same without the function of a defaultdict, whose text is an address."""
    if isinstance(value, collections.defaultdict):
        value = dict(value)
    if type(value) is dict:
        return {k: plain(v) for k, v in value.items()}
    return [plain(v) for v in value] if type(value) is list else value


# Some of these methods commit what they did so far.
env.cr.commit = lambda: None
real_rollback = env.cr.rollback
asked = dict.fromkeys(json.loads(line)[0] for line in open(os.environ["ASK"]))
of = {name: [c.__module__ for c in type(env["account.move"]).__mro__ if name in vars(c)] for name in asked}
print("DEFINED " + json.dumps(of), flush=True)
for line in open(os.environ["ASK"]):
    name, ids = json.loads(line)
    before = sequences()
    env.invalidate_all()
    moves = env["account.move"].browse(ids)
    company = moves.company_id.ids
    moves = moves.with_context(allowed_company_ids=company)
    env.invalidate_all()
    try:
        gave = repr(plain(getattr(moves, name)()))
        moves.env.flush_all()
        env.cr.execute(STATE)
        said, through = ["gave", gave, env.cr.fetchone()[0]], []
    except Exception as e:
        kind = type(e)
        named = kind.__name__ if kind.__module__ == "builtins" else f"{kind.__module__}.{kind.__qualname__}"
        said = ["raised", named, str(e.args[0]) if e.args else ""]
        # Which addons it went through on its way there.
        through = [frame.f_globals.get("__name__", "") for frame, _ in traceback.walk_tb(e.__traceback__)]
        through = sorted({name for name in through if name.startswith("odoo.addons.")})
    real_rollback()
    env.transaction.clear()
    sequences(before)
    # What was set back stays so, whatever is rolled back next.
    print("ASKED " + json.dumps([name, ids, said, through], ensure_ascii=False), flush=True)
