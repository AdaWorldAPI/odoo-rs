# Writes what Odoo's registry knows of the fields od-orm works with, as TSV.
# Read from the running registry, after every module has had its say.
#
# Run through `odoo-bin shell` on a database with `account` installed.
# REGISTRY_OUT is the directory, REGISTRY_MODELS a space-separated list of models.
import functools
import inspect
import json
import os

from odoo import release
from odoo.fields import Domain

COLUMNS = "model field type comodel inverse_name domain related compute store given digits currency_field company_dependent default inverse context depends relation precompute copy ondelete readonly search class own".split()
# What the columns say already, or nobody here may ask.
SAID = set("""name model_name type comodel_name inverse_name related compute store company_dependent default inverse relation column1 column2 precompute
copy ondelete readonly search currency_field related_field inherited_field string help _args__ _depends _depends_context _extra_keys__ _module _modules _sequence
_setup_done _direct _toplevel _explicit _base_fields__""".split())


def plain(value):
    """A value as JSON has it, a tuple as a list. Raises TypeError for any other."""
    if value is None or isinstance(value, (bool, int, float, str)):
        return value
    if isinstance(value, (list, tuple, Domain)):
        return [plain(v) for v in value]
    if isinstance(value, dict) and all(isinstance(key, str) for key in value):
        return {key: plain(v) for key, v in value.items()}
    raise TypeError(value)


def own(field):
    """What a field has besides, where that is not what its class has: as JSON, with
    the names of those that are no plain value under `?`."""
    given, others = {}, []
    for name, value in sorted(vars(field).items()):
        if name in SAID or isinstance(getattr(type(field), name, None), functools.cached_property):
            continue
        if name in dir(type(field)) and getattr(type(field), name) == value:
            continue
        try:
            given[name] = plain(value)
        except TypeError:
            others.append(name)
    if others:
        given["?"] = others
    return given and json.dumps(given, separators=(",", ":"))


def called(by):
    """What a `lambda self: self.method("a", "b")` calls, as `method(a,b)`; `?` for another."""
    code = by.__code__
    names, texts = code.co_names, code.co_consts[1 if code.co_consts[:1] == (None,) else 0:]
    if len(names) != 1 or not texts or not all(isinstance(text, str) for text in texts):
        return "?"
    # What reads this takes the texts apart at the commas.
    if any(not text or set(text) & set(",()\t\n") for text in texts):
        return "?"
    # Nothing but that gives the same answer when the method gives back what it was given.
    given = []
    self = type("", (), {names[0]: lambda self, *args: given.append(args)})()
    try:
        by(self)
    except Exception:
        # It makes something of the answer, which there is none here.
        return "?"
    return f"{names[0]}({','.join(texts)})" if given == [texts] else "?"


def flag(v):
    return "1" if v else ""


def domain(field):
    """A one2many's domain when it is a literal, for the reader to accept or refuse.
    One that is a text is for the client only, and the field has all records."""
    d = getattr(field, "domain", None)
    if not d or isinstance(d, str):
        return ""
    return json.dumps(d) if isinstance(d, list) else "?"


def default(field):
    """A default that is a value, as JSON; `?` for one that is computed, with the name
    of the function when it has one."""
    if field.default is None:
        return ""
    value = field.default(None) if field.default.__code__.co_filename.endswith("odoo/orm/fields.py") else field.default
    if isinstance(value, (bool, int, float, str, dict)):
        return json.dumps(value)
    name = f"{value.__module__}.{value.__qualname__}"
    return "?" if "<" in name else f"?{name}"


def onchange(model):
    """By field, the names of what is called after a form changed it, as JSON. What
    Odoo makes for `change_default=True` has none."""
    of = {name: [getattr(f, "__name__", "") for f in called] for name, called in model._onchange_methods.items()}
    return json.dumps(of, separators=(",", ":")) if of else ""


rows, orders, checks, deletions = [], [], [], []
for model in sorted(os.environ["REGISTRY_MODELS"].split()):
    # Odoo sets the last two when it loads the model.
    orders.append([model, "?" * isinstance(inspect.getattr_static(type(env[model]), "_order"), property) + env[model]._order, env[model]._rec_name, env[model]._active_name, flag(env[model]._transient), flag(env[model]._abstract), env[model]._table, env[model]._table_query and "?", env[model]._depends and "?", " ".join(sorted({c._name for c in type(env[model]).__mro__ if getattr(c, "_name", None)} - {model})), onchange(env[model]), flag(env[model]._allow_sudo_commands), flag(env[model]._check_company_auto)])
    for check in env[model]._constraint_methods:
        # One whose fields a function names is wrapped once they are known.
        inner = [c.cell_contents for c in check.__closure__ or () if callable(c.cell_contents)] if check.__name__ == "wrapper" else []
        checks.append([model, (inner or [check])[0].__name__, ",".join(sorted(check._constrains))])
    deletions += sorted([model, check.__name__] for check in env[model]._ondelete_methods)
    # The order that they are computed in is the one that they are declared in.
    for name, f in env[model]._fields.items():
        if name == "id":
            continue
        compute = f.compute if isinstance(f.compute, str) else flag(f.compute) and called(f.compute)
        if f.related:
            compute = ""
        digits = f.get_digits(env) if f.type == "float" else None
        rows.append([
            model, name, f.type, f.comodel_name if f.relational else "", getattr(f, "inverse_name", "") if f.type == "one2many" else "",
            domain(f) if f.type == "one2many" else "", f.related or "", compute, flag(f.store), flag(f.compute and not f.related and not f.readonly),
            digits and str(digits[1]) or "", f.get_currency_field(env[model]) if f.type == "monetary" else "", flag(f.company_dependent), default(f),
            f.inverse if isinstance(f.inverse, str) else flag(f.inverse and not f.related) and "?", ",".join(env.registry.field_depends_context[f]), ",".join(env.registry.field_depends[f]),
            f"{f.relation}:{f.column1}:{f.column2}" if f.type == "many2many" and f.store else "", flag(f.precompute),
            flag(f.copy), f.ondelete or "" if f.type == "many2one" and f.store else "", flag(f.readonly),
            f.search if isinstance(f.search, str) and not f.related else flag(f.search) and "?",
            f"{type(f).__module__}.{type(f).__qualname__}".removeprefix("odoo.orm."), own(f),
        ])
for name, columns, table in (("fields.tsv", COLUMNS, rows), ("models.tsv", ["model", "order", "rec_name", "active_name", "transient", "abstract", "table", "table_query", "depends", "derives", "onchange", "allow_sudo_commands", "check_company_auto"], orders), ("constraints.tsv", ["model", "method", "fields"], checks), ("ondelete.tsv", ["model", "method"], deletions)):
    out = open(os.path.join(os.environ["REGISTRY_OUT"], name), "w")
    out.write(f"# Odoo {release.version} at 9cd6f090a8a21d9531c70ceec7f5c51271e24168, module `account` and what it needs. By scripts/oracle/export_registry.py.\n")
    out.write("\t".join(columns) + "\n")
    for row in ([c or "" for c in r] for r in table):
        assert not any("\t" in c or "\n" in c for c in row), row
        out.write("\t".join(row) + "\n")
    out.close()


# What a change makes due and in which order: the fields on the same record, then
# those that lead to it by a relation.
def tree(of):
    root = [str(f) for f in of.root if f.compute and f.store and f.model_name in exported]
    below = [[str(by), part] for by, others in of.items() if (part := tree(others))]
    return [root, below] if root or below else None


exported = {model for model, *_ in orders}
with open(os.path.join(os.environ["REGISTRY_OUT"], "triggers.tsv"), "w") as out:
    out.write(f"# Odoo {release.version} at 9cd6f090a8a21d9531c70ceec7f5c51271e24168, module `account` and what it needs. By scripts/oracle/export_registry.py.\n")
    out.write("field\ttree\n")
    for model in sorted(exported):
        for f in env[model]._fields.values():
            if found := tree(env.registry.get_field_trigger_tree(f)):
                out.write(f"{f}\t{json.dumps(found, separators=(',', ':'))}\n")
print("EXPORTED", len(rows))
env.cr.rollback()
