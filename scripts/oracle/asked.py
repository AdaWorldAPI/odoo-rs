# How method_odoo.py and window_odoo.py call a method of Odoo and print what it gave.
# They run it with their own names, those of `odoo-bin shell`.
import collections
import datetime
import json
import os
import traceback

from odoo import models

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


def encoded(value):
    """An argument as JSON: what that has no word for is an object with one key."""
    if isinstance(value, models.BaseModel):
        return {"records": [value._name, value.ids]}
    if type(value) is datetime.date:
        return {"date": value.isoformat()}
    if isinstance(value, dict):
        return {"dict": [[encoded(k), encoded(v)] for k, v in value.items()]}
    if isinstance(value, tuple):
        return {"tuple": [encoded(v) for v in value]}
    if isinstance(value, list):
        return [encoded(v) for v in value]
    assert value is None or type(value) in (bool, int, float, str), f"no argument: {value!r}"
    return value


# Some of these methods commit what they did so far.
env.cr.commit = lambda: None
real_rollback = env.cr.rollback


def asked_one(name, moves, keywords, on=None):
    """ Call the method `name` of records in a transaction that is taken back, and
    print what it gave; what it gave, or None when it raised. """
    before, done = sequences(), None
    given = {k: encoded(v) for k, v in keywords.items()}
    env.invalidate_all()
    try:
        done = getattr(moves, name.rpartition(".")[2])(**keywords)
        gave = repr(plain(done))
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
    print("ASKED " + json.dumps([name, moves.ids, said, through, given, on], ensure_ascii=False), flush=True)
    return done
