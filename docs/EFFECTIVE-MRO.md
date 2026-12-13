# Effective method resolution order of `account.move`

Status: cold, source-backed evidence for the pinned Odoo `9cd6f090`. This is
not an Odoo registry.

## What changed

`closure::Closure` now carries `mro`: the model's effective method
resolution order over its definition classes, most specific first, recovered
by `effective_mro`. If the order cannot be derived, `mro` is empty and
`mro_refusals` says why. `Closure::declarations` follows `mro`, and each
`Declaration` carries `mro_index` (its position in that order, or `None`).

The previous order is kept as the fallback for an underived closure:
1. role;
2. inheritance distance (`hops`);
3. latest-loaded addon (`load_rank`);
4. path.

It is right between roles and between the files of one model. It is not
right between two models of one role, and it said so nowhere. A fallback
declaration has `mro_index: None`, so a consumer can refuse a tie instead of
trusting it.

`ModelDecl::inherit` now keeps `_inherit` in source order. It used to be
sorted.

## How the order is recovered

The order is recovered by replaying, from source, the steps that build the
registry class:

| step | Odoo source at the pin | what is replayed |
|---|---|---|
| module order | `odoo/modules/module_graph.py` `ModuleNode.depth`, `ModuleGraph.__iter__` | `base` first, then (depth, name) |
| definition order in a module | `odoo/orm/models.py` `MetaModel.__init__` (`_module_to_models__`), `odoo/orm/registry.py` `Registry.load` | Python import order from the addon's `__init__.py`; top-level statements in order; each module once, after its parent packages; a `try` body then its `finally`; `if TYPE_CHECKING:` not run |
| composition | `odoo/orm/model_classes.py` `add_to_registry` (`:193-209`), `odoo/tools/misc.py` `LastOrderedSet` | each definition's bases `[definition, *_inherit, base]`, an extension splicing in the model's previous bases |
| linearization | Python C3 over the registry classes' bases (`_prepare_setup` assigns them) | C3 in Rust |

Several things are kept apart:
- **Python class inheritance** of a definition class: only the model
  classes are accepted, and anything else is refused.
- **`_inherit` method composition**: in the order.
- **`_inherits` field delegation**: outside the order; it lends fields with
  `mro_index: None` and never methods.
- **Source declaration order** and **load order**: both inputs to the order.
- **Extension precedence**: a later-loaded extension comes first, including
  before the model's own file.

The **effective receiver context** stays the consumer's to state. The order
is per model, and a method declared in a mixin runs with the consumer
model's recordset.

## Refusals: never guessed

The order is not derived, and the closure falls back with every
`mro_index` `None`, when any of these occurs:
- a parent model that is not installed in the closure;
- a block that source cannot decide runs (a top-level `if` other than
  `TYPE_CHECKING`, a `try` handler or `else`) and that would register a
  model, directly or through a module it imports. Such a block is run on a
  copy of the loader state, which is then restored; a block that registers
  nothing (for example `mail/controllers/mail.py`'s vendored `send_file`
  fallback) cannot change the order and is not refused;
- a model class whose `_name`, `_inherit` or `_register` is not a literal
  (for `_inherit`, a string or a list or tuple only of strings), which would
  otherwise read as fewer parents or none;
- a model class with Python bases other than the model classes;
- an `_inherit` list without `_name` (Odoo derives that name from the class
  name, and that is not followed);
- an extension of a model that is not yet defined;
- a hierarchy with no consistent C3 linearization;
- one file defining a model in two classes.

## Witnesses

- **Independent reference.** `tools/odoo_mro_reference.py` rebuilds the same
  composition with real Python classes and reads Python's own `__mro__`. On
  the pinned checkout it gives the 17-entry order below, equal entry for
  entry to the Rust harvest, with no refusal on either side.
- **Synthetic falsifiers.** `tests/effective_mro.rs` covers:
  - two mixins, with reversed `_inherit` reversing the winner;
  - a diamond, where C3 differs from a depth-first walk;
  - a later extension overriding the definition;
  - an extension adding a mixin, where `LastOrderedSet` moves `base` behind
    it;
  - two addons of one depth, where the name decides;
  - a continuation, as the next declaration at a higher position;
  - delegation, with fields and no methods, outside the order;
  - seven undecidable inputs, which are refused on both sides: a missing
    parent, a conditional import, a nameless `_inherit` list, a non-literal
    `_inherit`, a list with a non-literal element, and a model import in an
    exception handler or a `try` else block;
  - an exception-dependent import that registers no model, which is not
    refused;
  - a `TYPE_CHECKING` import, which is not executed;
  - `from .models.move import X`, which runs `models/__init__.py` first;
  - a `finally` import, which runs.

  Each derived case is also checked against the Python reference when
  `python3` is installed.
- **Regeneration.** `the_committed_closure_regenerates_from_source` (with
  `ODOO_SRC`) checks every file's sha256 and regenerates the committed JSON
  byte for byte.

## `account.move` at `9cd6f090`

1. `account/models/account_bank_statement_line.py` (extension)
2. `account/models/account_payment.py` (extension)
3. `account/models/account_move.py`
4. `portal/models/portal_mixin.py`
5. `mail/models/mail_thread_main_attachment.py`
6. `portal/models/mail_thread.py` (extension of `mail.thread`)
7. `mail/models/mail_thread.py`
8. `mail/models/mail_activity_mixin.py`
9. `account/models/sequence_mixin.py`
10. `account/models/product_catalog_mixin.py`
11. `product/models/product_catalog_mixin.py`
12. `account/models/account_document_import_mixin.py`
13. – 17. `base` extensions: `mail`, `html_editor`, `web`, then `base`'s own
    `ir_ui_view.py` and `ir_model.py`.

`BaseModel` follows.

## Effect on existing consumers (census, old closure vs new)

- **Declarations.**
  - 367 names are declared in the closure. 2 change their first declaration:
    - `write`: `sequence_mixin` → `mail_thread`;
    - the class attribute `_inherit`: `account_move.py` → the
      `account_bank_statement_line.py` extension, which loads later and so
      precedes the model's own file.
  - 6 names had two different models of one role in the old order: `write`,
    `_message_post_after_hook`, `_thread_to_store`, `_name`, `_description`
    and `_inherit`. All 6 are now ordered by the witnessed MRO. For
    `_message_post_after_hook` and `_thread_to_store`, the old first
    declaration was already the right one.
- **Read crosswalk** (`ore_crosswalk`). All 1208 classified reads are
  identical, and so are the slag and the coverage. The read heads the
  closure decides are fields, and no field changes its first declaration.
- **Class proposals.** `data/account_move.9cd6f090.proposals.json`
  regenerates byte-identically.
- **DT64 census** (`tests/dt64_census.rs`): passes unchanged.
- **erp-rs** (`erp-harvest`'s self-call and `super()` continuation
  resolution) is a separate PR in that repository, against this closure.

## Relation to Gate A

`docs/D-BEHAVIOR-EQSAT-0-GATE-A.md` item 4 names a pinned effective registry
and installed-addon ordering as missing. This supplies a **load-mode replay
of the declaring addon's dependency closure**, not an installed registry:
- an addon outside the closure that extends one of these models is not
  counted;
- `update`-mode phases, where to-install modules load after installed ones,
  are not modelled.

Item 2's `_inherit` / `_inherits` distinction is the closure's
`inherit` / `inherits`, which it already carried. Item 3's effect order
inside method bodies is untouched.
