# /// script
# requires-python = ">=3.10"
# ///
"""Independent reference for an Odoo model's effective method order.

Rebuilds, from the source of an Odoo checkout, what Odoo's registry does
when it loads modules in 'load' mode, and lets Python compute the C3
linearization itself:

1. Module order: `base` first, then every other module sorted by
   (depth, name), depth being the longest path to `base` along manifest
   `depends` (odoo/modules/module_graph.py ModuleNode.depth, ModuleGraph.__iter__).
2. Definition order inside a module: the order in which its model classes
   are created, i.e. Python import order starting at the addon's
   `__init__.py` (odoo/orm/models.py MetaModel.__init__ appends to
   _module_to_models__). Imports are followed as Python executes them:
   top-level statements in order, a module executed once.
3. Composition: odoo/orm/model_classes.py add_to_registry, with
   LastOrderedSet (odoo/tools/misc.py), applied to every definition in
   order; then each registry class's __bases__ is set to its
   _base_classes__, as _prepare_setup does, and Python's own type machinery
   computes __mro__.

Each definition becomes a real Python class carrying its declared members,
so a member's resolution is Python's own attribute lookup order.

Usage: python3 -I odoo_mro_reference.py <odoo-root> <model> <addon>...
Prints JSON: the module order, the effective MRO of <model> as
(path, model, class index) entries, and any refusal.
"""
import ast
import json
import os
import sys


class LastOrderedSet:
    """odoo.tools.misc.LastOrderedSet: an added element moves to the end."""

    def __init__(self, items=()):
        self._d = {}
        for i in items:
            self.add(i)

    def add(self, x):
        self._d.pop(x, None)
        self._d[x] = None

    def __iter__(self):
        return iter(self._d)


def addon_root(root, addon):
    for rel in (f"addons/{addon}", f"odoo/addons/{addon}"):
        if os.path.isfile(os.path.join(root, rel, "__manifest__.py")):
            return rel
    return None


def manifest_depends(root, rel):
    tree = ast.parse(open(os.path.join(root, rel, "__manifest__.py")).read())
    for node in tree.body:
        if isinstance(node, ast.Expr) and isinstance(node.value, ast.Dict):
            for k, v in zip(node.value.keys, node.value.values):
                if isinstance(k, ast.Constant) and k.value == "depends":
                    return [e.value for e in v.elts]
    return []


def module_order(root, addons):
    deps = {a: manifest_depends(root, addon_root(root, a)) for a in addons}
    memo = {}

    def depth(a):
        if a not in memo:
            memo[a] = max((depth(d) + 1 for d in deps[a]), default=0)
        return memo[a]

    missing = sorted({d for ds in deps.values() for d in ds} - set(addons))
    if missing:
        raise SystemExit(json.dumps({"refused": f"dependencies outside the addon set: {missing}"}))
    phase = lambda a: 0 if a == "base" else 1
    return sorted(addons, key=lambda a: (phase(a), depth(a), a))


def string_items(node):
    # A literal string, or a list or tuple made only of literal strings;
    # None for anything else, never a shorter list.
    if isinstance(node, ast.Constant) and isinstance(node.value, str):
        return [node.value]
    if isinstance(node, (ast.List, ast.Tuple)):
        items = [e.value for e in node.elts
                 if isinstance(e, ast.Constant) and isinstance(e.value, str)]
        return items if len(items) == len(node.elts) else None
    return None


MODEL_BASES = {"models.Model", "models.AbstractModel", "models.TransientModel",
               "Model", "AbstractModel", "TransientModel", "models.BaseModel", "BaseModel"}


def dotted(node):
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        d = dotted(node.value)
        return d and f"{d}.{node.attr}"
    return None


class Loader:
    """Executes an addon's imports in Python's order and records model classes."""

    def __init__(self, root):
        self.root = root
        self.done = set()
        self.defs = []  # (module, path, class index in file, class facts)
        self.refusals = []

    def module_file(self, dotted_mod):
        # odoo.addons.<addon>.<...> -> path of package __init__ or module file
        parts = dotted_mod.split(".")
        if parts[:2] != ["odoo", "addons"] or len(parts) < 3:
            return None
        rel = addon_root(self.root, parts[2])
        if rel is None:
            return None
        base = os.path.join(rel, *parts[3:])
        if os.path.isfile(os.path.join(self.root, base, "__init__.py")):
            return os.path.join(base, "__init__.py")
        if os.path.isfile(os.path.join(self.root, base + ".py")):
            return base + ".py"
        return None

    def run(self, dotted_mod):
        if dotted_mod in self.done:
            return
        self.done.add(dotted_mod)
        path = self.module_file(dotted_mod)
        if path is None:
            return
        package = dotted_mod if path.endswith("__init__.py") else dotted_mod.rsplit(".", 1)[0]
        addon = dotted_mod.split(".")[2]
        tree = ast.parse(open(os.path.join(self.root, path)).read())
        self.execute(tree.body, package, addon, path, [0])

    def execute(self, body, package, addon, path, index):
        # Top-level statements in execution order. A `try` body and its
        # `finally` run in place. `if TYPE_CHECKING:` is false at run time,
        # so its body never runs. A block source cannot decide (any other
        # `if`, a `try` handler or `else`) goes to `undecided`.
        for stmt in body:
            if isinstance(stmt, ast.Try):
                self.execute(stmt.body, package, addon, path, index)
                for h in stmt.handlers:
                    self.undecided(h.body, package, addon, path, index)
                self.undecided(stmt.orelse, package, addon, path, index)
                self.execute(stmt.finalbody, package, addon, path, index)
            elif isinstance(stmt, ast.If):
                if dotted(stmt.test) in ("TYPE_CHECKING", "typing.TYPE_CHECKING"):
                    self.execute(stmt.orelse, package, addon, path, index)
                else:
                    self.undecided(stmt.body, package, addon, path, index)
                    self.undecided(stmt.orelse, package, addon, path, index)
            elif isinstance(stmt, ast.ImportFrom):
                if stmt.level:
                    base = package.split(".")
                    if stmt.level > 1:
                        base = base[: -(stmt.level - 1)]
                    target = ".".join(base + ([stmt.module] if stmt.module else []))
                else:
                    target = stmt.module or ""
                if not target.startswith("odoo.addons."):
                    continue
                # Every parent package runs before the module itself.
                parts = target.split(".")
                for i in range(3, len(parts) + 1):
                    self.run(".".join(parts[:i]))
                for alias in stmt.names:
                    # `from . import x` imports submodule x if it exists
                    self.run(f"{target}.{alias.name}")
            elif isinstance(stmt, ast.Import):
                for alias in stmt.names:
                    if alias.name.startswith("odoo.addons."):
                        parts = alias.name.split(".")
                        for i in range(3, len(parts) + 1):
                            self.run(".".join(parts[:i]))
            elif isinstance(stmt, ast.ClassDef):
                facts = self.class_facts(stmt)
                if facts is not None:
                    self.defs.append((addon, path, index[0], facts))
                    index[0] += 1

    def undecided(self, body, package, addon, path, index):
        # Run the block on the current state, then restore it. If it would
        # register a model (directly or through an import) the order is
        # refused; otherwise it cannot change the order.
        defs, refusals, done = len(self.defs), len(self.refusals), set(self.done)
        self.execute(body, package, addon, path, [index[0]])
        changed = len(self.defs) > defs or len(self.refusals) > refusals
        del self.defs[defs:]
        del self.refusals[refusals:]
        self.done = done
        if changed:
            self.refusals.append(f"{path}: an undecided block registers a model or imports one")

    def class_facts(self, cls):
        bases = [dotted(b) for b in cls.bases]
        name = inherit = None
        inherit_is_str = False
        register = True
        unread = []
        fields, methods, attributes = [], [], []
        for s in cls.body:
            if isinstance(s, ast.FunctionDef) or isinstance(s, ast.AsyncFunctionDef):
                methods.append(s.name)
            elif isinstance(s, ast.Assign):
                for t in s.targets:
                    if not isinstance(t, ast.Name):
                        continue
                    if t.id == "_name":
                        if isinstance(s.value, ast.Constant) and isinstance(s.value.value, str):
                            name = s.value.value
                        else:
                            unread.append("_name")
                    elif t.id == "_inherit":
                        inherit = string_items(s.value)
                        if inherit is None:
                            unread.append("_inherit")
                        inherit_is_str = isinstance(s.value, ast.Constant)
                    elif t.id == "_register":
                        if isinstance(s.value, ast.Constant) and isinstance(s.value.value, bool):
                            register = s.value.value
                        else:
                            unread.append("_register")
                    v = s.value
                    is_field = (isinstance(v, ast.Call) and isinstance(v.func, ast.Attribute)
                                and dotted(v.func.value) == "fields")
                    (fields if is_field else attributes).append(t.id)
        if unread:
            self.refusals.append(f"{cls.name}: {', '.join(unread)} not a literal")
            return None
        if not register:
            return None
        if name is None and inherit is None:
            return None  # not a model definition (no _name, no _inherit)
        if not bases:
            return None  # made by `type`, not MetaModel: registers nothing
        if not all(b in MODEL_BASES for b in bases):
            self.refusals.append(f"{cls.name}: python bases {bases} are not only model classes")
        if name is None and inherit_is_str:
            name = inherit[0]  # MetaModel: `_inherit = 'x'` sets `_name = 'x'`
        if name is None:
            # MetaModel derives the name from the class name: not followed.
            self.refusals.append(f"{cls.name}: _inherit list without _name")
            return None
        return {"class": cls.name, "name": name, "inherit": inherit or [],
                "fields": fields, "methods": methods, "attributes": attributes}


def build(root, model, addons):
    order = module_order(root, addons)
    loader = Loader(root)
    for addon in order:
        loader.run(f"odoo.addons.{addon}")
    by_module = {}
    for addon, path, index, facts in loader.defs:
        by_module.setdefault(addon, []).append((path, index, facts))

    class BaseModelStub:  # odoo.orm.models.BaseModel and its subclasses
        pass

    registry, base_classes, tag = {}, {}, {}
    for addon in order:
        for path, index, facts in by_module.get(addon, []):
            members = {m: (path, facts["name"], index) for m in
                       facts["methods"] + facts["attributes"] + facts["fields"]}
            d = type(f"{facts['class']}@{path}", (BaseModelStub,), dict(members))
            tag[d] = (path, facts["name"].replace(".", "_"), index)
            name = facts["name"]
            parents = list(facts["inherit"]) + (["base"] if name != "base" else [])
            if name in parents:
                if name not in registry:
                    loader.refusals.append(f"{path}: extends {name} before it exists")
                    continue
                cls = registry[name]
            else:
                cls = type(name, (d,), {})
                registry[name] = cls
            bases = LastOrderedSet([d])
            ok = True
            for p in parents:
                if p not in registry:
                    loader.refusals.append(f"{path}: parent {p} of {name} is not in the registry")
                    ok = False
                    continue
                if p == name:
                    for b in base_classes.get(name, ()):
                        bases.add(b)
                else:
                    bases.add(registry[p])
            if ok:
                base_classes[name] = tuple(bases)
    # _prepare_setup: assign every registry class's bases; Python computes C3.
    pending = list(registry)
    for _ in range(len(pending) + 1):
        failed = []
        for name in pending:
            if name not in base_classes:
                continue  # its definition was refused; the refusal is reported
            try:
                registry[name].__bases__ = base_classes[name]
            except TypeError:
                failed.append(name)
        if not failed:
            break
        pending = failed
    if failed:
        # Some registry class kept its stub bases: no order is derived.
        loader.refusals.append(f"registry bases not assignable: {sorted(pending)}")
        return {"order": order, "refusals": loader.refusals, "registry_bases_unassigned": pending}
    # The model is named exactly, or underscore-normalised as the closure
    # names models; a normalised name two registry names share is refused.
    target = registry.get(model)
    if target is None:
        matches = [n for n in registry if n.replace(".", "_") == model]
        if len(matches) > 1:
            loader.refusals.append(f"{model} matches {sorted(matches)}")
            return {"order": order, "refusals": loader.refusals}
        target = registry[matches[0]] if matches else None
    if target is None:
        return {"order": order, "refused": f"{model} is not in the registry", "refusals": loader.refusals}
    mro = [list(tag[c]) for c in target.__mro__ if c in tag]
    return {"order": order, "mro": mro, "refusals": loader.refusals,
            "registry_bases_unassigned": []}


if __name__ == "__main__":
    root, model, *addons = sys.argv[1:]
    # The model is named with dots in Odoo; accept the underscore form too.
    print(json.dumps(build(root, model, sorted(set(addons) | {"base"})), indent=1))
