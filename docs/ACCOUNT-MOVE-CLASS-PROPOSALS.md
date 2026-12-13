# `account.move` class proposals from the pinned ruff ore

Status: inert proposals over one source file. No classid is minted, nothing is
registered in DT64, and no Rust is generated from them. They are not a compiled,
generated or verified Odoo class.

## Chain

```
Odoo 19.0 9cd6f090, addons/account/models/account_move.py (sha256 9d15996a…)
  -> ruff_python_spo + ruff_spo_triplet::expand          (ruff ad0f825b)
  -> data/account_move.9cd6f090.ore.ndjson               (3,079 triples)
  + closure: account's dependency closure, 16 files + BaseModel (see Closure)
  -> ore_crosswalk: field facts, inheritance edges, typed slag
  -> class_proposer (port of zammad-rs rails-codegraph)  + oracle trace
  -> data/account_move.9cd6f090.proposals.json
```

The oracle trace `data/account_move.posting.oracle.json` is derived from the
erp-rs posting observations (read from erp-rs `414680e1`, both files recorded on
Odoo `9cd6f090`) by `scripts/oracle_from_erp_rs.py`: 53 cases, one per recorded
step after the first, each saying whether `state` changed. `numbered` in the
observations is `bool(name and name != '/')`, so a flip of it means `name`
changed, and no flip says nothing about `name`: a case lists `name` (as
changed) only when `numbered` flipped. `lines`, `debit` and `credit` are
aggregates over `line_ids` and are not mapped.

Regenerate (the closure needs `account`'s 17 addons and `odoo/orm/models.py`
checked out at `9cd6f090`):

```sh
python3 scripts/oracle_from_erp_rs.py /path/to/erp-rs data/account_move.posting.oracle.json
ODOO_SRC=/path/to/odoo@9cd6f090 cargo run -p od-ontology --features cli --bin od-ore-harvest
REQUIRE_SOURCES=1 ODOO_SRC=/path/to/odoo@9cd6f090 cargo test -p od-ontology --test odoo_class_proposer
REQUIRE_SOURCES=1 ODOO_SRC=/path/to/odoo@9cd6f090 cargo test -p od-ontology --features cli --test closure_harvest
```

## Harvest baseline

The erp-rs harvest (ruff `9752608`) reported 2,920 triples, 896 codegraph rows
and 87 slag items. Re-run on 2026-12-12:

- erp-rs `odoo-harvest`, Odoo `9cd6f090`, ruff `9752608`: byte-identical to
  the committed `harvest/`.
- the same with ruff `main` (`bc9fa0ab`): byte-identical. No ruff change since
  `9752608` touches this file's ore; all six demanded facts are still absent.
- the same with Odoo at the AdaWorldAPI fork's `19.0` head (`21215b1c`): 2,921
  triples (`depends_on` 343 -> 342, `reads_field` 1,068 -> 1,070), slag
  unchanged at 87. One change sits on the posting path: `_post`'s empty-lines
  guard reads `invoice_line_ids` for invoices instead of `line_ids`. The
  observations are at `9cd6f090`, so the pin stays there.
- odoo-rs `od-ore-harvest` (ruff `bc9fa0ab`, same file): 2,920 triples, the
  same ore erp-rs uses.

Re-harvested on 2026-12-13 with ruff `ad0f825b` (ruff#167: a name rebound to
another value no longer keeps its old recordset binding, and locals derived
from the own recordset, such as `self.filtered(...)` or `self - other`, are
bound): 3,079 triples, 165 new and 6 removed against the 2,920. Most new
facts are compute methods writing their own fields and reads in
`self.filtered(...)` loops; four facts of `_copy_recurring_entries` are lost
because `for record, next_date in ...` unpacks a list. erp-rs still harvests
with ruff `9752608` and keeps the 2,920-triple ore until it re-pins.

## Closure

An Odoo model is more than its file. `od_ontology::closure` harvests where
`account_move`'s other declarations live, bounded by `account`'s dependency
closure from the manifests (17 addons; `sms`, `snailmail`, `rating` and
`mass_mailing`, which also extend `mail.thread`, are outside it and do not
count). It is committed with a sha256 per file in
`data/account_move.9cd6f090.closure.json`:

| Role | Files |
| --- | --- |
| extends `account_move` | `account_payment.py` (`payment_ids`), `account_bank_statement_line.py` (`statement_line_ids`) |
| base, along `_inherit` | `sequence_mixin.py`, `account_document_import_mixin.py`, `product_catalog_mixin.py` (product and account), `portal_mixin.py`, `mail_activity_mixin.py`, `mail_thread_main_attachment.py`, and through it `mail_thread.py` (mail and portal) |
| extends `base` | `models.py` of `mail`, `web` and `html_editor`; `ir_ui_view.py` and `ir_model.py` of `base` |
| framework | `BaseModel`, `AbstractModel` and `Model` in `odoo/orm/models.py` (222 members: methods, class attributes, annotations, `__slots__`) |

ruff supplies fields and methods (the same frontend as the ore). The class
bodies supply what the ore does not carry: class attributes
(`_sequence_index`), and whether each base came from `_inherit` or
`_inherits`; a delegated base lends fields and no methods. `account_move.py`
names all six bases in `_inherit` and has no `_inherits`.

As in zammad-rs, the closure resolves reads and adds no rows: the 29 fields
the model has from other files are counted (`closure_fields_not_rows`), and
the rows stay the 143 of `account_move.py`. A name the closure does not
declare stays unresolved (`ReadTargetNotInClosure`, remedy: observe an
installed registry), because an addon outside the closure or run-time code
may declare it.

## Crosswalk

| | |
| --- | --- |
| Fields of `account_move` | 143 |
| `emitted_by` / `writes_field` triples onto them | 94 / 111 (the other four `writes_field` triples name `display_name` and `access_url`, which the ore does not declare as fields, and the paths `invoice_line_ids.price_unit` and `line_ids.quantity`) |
| Distinct emitters kept | 205; 91 fields have two or more |
| `inherits_from` edges | 6, every kind `Inherit` (witnessed by the class body); `Unknown` without the closure |
| Typed slag | 7: the 6 below and one own-method entry (43 without the closure: 6 unwitnessed kinds and 30 unresolved reads more) |

`currency_id` keeps all three emitters the ore records:
`emitted_by:_compute_currency_id`, `writes_field:_compute_currency_id` and
`writes_field:_onchange_invoice_vendor_bill`.

Slag, by reason (remedy for all: a ruff ore extension):

- `PermissionNotHarvested`, `GuardNotHarvested`: no triple carries a field's
  `groups=`, `readonly=` or `states=`. Every row says `NotHarvested`, never an
  empty value.
- `TriggerNotHarvested`: `@api.onchange` / `@api.constrains` trigger fields are
  not expanded to triples.
- `EffectOrderNotHarvested`: triples are unordered.
- `InheritKindNotWitnessed` (6, without the closure only): `inherits_from`
  does not say `_inherit` or `_inherits`. ruff's Odoo frontend reads
  `_inherit` only and does not harvest `_inherits` at all. The closure reads
  the model's class body and witnesses each kind.
- `CallNotEmitted`: `action_post` calls `self._post(soft=False)` (lines
  6230-6251). ruff emitted `action_post reads_field _post` for the attribute
  access, and no call.
- `WriteNotEmitted`: `_post` sets `state` to `posted` through
  `to_post.write({...})` (lines 5601-5846).

## Reads

ruff records every attribute load on a bound recordset as `reads_field`, so
the 1,208 `reads_field` triples are not all field reads. The crosswalk gives
each one kind (`ReadKind`), and the kinds sum to 1,208. Without the closure
39 stay unresolved; with it, every read is placed, each with the file that
declares it:

| Kind | Without closure | With closure | Example |
| --- | --- | --- | --- |
| field of `account_move` | 519 | 519 | `currency_id`; `line_ids.mapped` reduces to `line_ids` |
| automatic field (`id`, `display_name`, the access-log fields) | 21 | 21 | `id` |
| path through a field | 87 | 90 | `line_ids.balance`, `message_main_attachment_id.mimetype` |
| method of `account_move` | 239 | 239 | `action_post` loading `self._post` |
| `BaseModel` name | 303 | 303 | `env`, `mapped`, `_check_company_domain` |
| field of an extension of `account_move` | | 2 | `payment_ids` |
| inherited field | | 3 | `access_token` (`portal.mixin`) |
| inherited method | | 29 | `message_post` (`mail.thread`), `_get_html_link` (`base`, extended by `mail`) |
| class attribute | | 2 | `_sequence_index` (`account_move.py` sets `"journal_id"` over the mixin's `False`), `_name` |
| unresolved | 39 | 0 | |

A declared method named like an ORM verb stays the model's own method
(`account_move` overrides `create`, `write`, `unlink` and `copy`), and the
model's own class attribute `_name` wins over `BaseModel`'s. Without the
closure the 39 unresolved reads name 30 targets, each one
`ReadTargetNotInFile` slag that lists its readers. The hand-written list of
`BaseModel` names is checked against the harvested framework members. The
239 own-method reads are one `SelfCallNotExpanded` entry: ruff records
these calls in `Function::self_calls`, and `ruff_spo_triplet::expand` does not
emit them.

Cross-checks (`tests/ore_reads.rs`, `tests/closure_reads.rs`,
`tests/dt64_census.rs`):

- The `CallNotEmitted` slag's near miss, `action_post reads_field _post`, is an
  own-method read.
- Every `self_calls` edge ruff resolves to a method of the class (232) is an
  own-method read of its caller. The other 7 own-method reads are loads that
  are not direct calls on the own recordset.
- With the closure, `field_reads` (method, class-attribute and ORM reads set
  aside, unresolved reads kept), and the automatic and closure fields added to
  the field basis, the DT64 census registers 300 of 360 defs: 83 with no
  classification, 283 with it but without the closure. The rest are refused
  on a relation path (23), a `depends_on` path (17) or an unported guard
  (20); none on an unplaced name. `action_post`, `create` and
  `_check_balanced` register; `_post` is refused on the relation path
  `line_ids.matched_debit_ids`.
- Cutting `mail_thread.py` from the closure makes `message_post` unresolved
  slag again; a delegated base lends fields and no methods.

## Proposals

23 proposals: 13 by shared emitter, 10 by shared `depends_on`. 40 of 143 rows
are in a proposal, 103 are not. One emitter proposal is `writes_field:_post`
(`auto_post`, `date`, `invoice_date`, `partner_bank_id`), which `_post` writes
through subsets of `self`. No proposal is by permission or guard, because
neither is harvested.

The oracle observes two fields, `state` and `name`, and no proposal contains
both, so every proposal is `not covered` and none has a truth. `name` is
observed only through the `numbered` projection: in the 20 cases where
`numbered` flipped, `state` changed too; in the other 33, `state` did not
change and the recording cannot say whether `name` did, so those cases do not
list `name`. `state` and `name` share no
witness the ore holds: `state`'s only emitter in the ore is `button_draft`,
because the `_post` write of `state` is slag (`to_post.write({...})`, where
`to_post` is also extended with records the harvest does not track), and `name` depends on `state`, which is an
ordering edge, not a shared witness.

## Falsifiers

`tests/odoo_class_proposer.rs`, 16 tests. Disable runs, each on the committed
tree and reverted after:

| Disable | Turns red |
| --- | --- |
| D1 `check_rows_keep_emitters` passes everything | `a_projection_that_drops_one_emitter_is_rejected`, `an_emitter_dropped_from_the_ore_disappears_from_the_crosswalk` |
| D2 the proposer skips its emitter-count identity | `the_proposer_refuses_rows_that_lost_an_emitter` |
| D3 an unwitnessed `inherits_from` defaults to `_inherit` | `inheritance_kind_stays_unknown_without_a_witness_and_distinct_with_one`, `the_committed_proposals_are_current` |
| D4 the posting demands always count as held | `the_posting_call_and_state_write_are_slag_and_the_check_binds`, `the_committed_proposals_are_current` |
| D5 a missing permission becomes `Known(empty)` | `facts_the_ore_does_not_hold_are_never_known_negatives`, `the_committed_proposals_are_current` |
| D6 a field keeps at most one emitter | 5 tests, among them `every_emitter_of_currency_id_reaches_the_proposals` |

Source gates: with `ODOO_SRC` at `9cd6f090` the ore regenerates byte-identical;
`REQUIRE_SOURCES=1` without `ODOO_SRC` fails; `ODOO_SRC` at `21215b1c` fails on
the file digest.

## What closes the next gap

The first information loss the data model cannot repair is in the ore: the
`action_post -> _post` call and the `_post` state write. With both, `state`
gains `_post` as an emitter and the posting path can be traced through the
codegraph instead of read by a person. The smallest upstream change is in
`ruff_python_spo`: emit a `calls` triple for a `self.<method>(...)` call whose
target is a method of the same class (today it becomes `reads_field`), and a
`writes_field` triple for each literal key of a `write({...})` dict.
The inheritance kind is witnessed by the closure's reading of the class body;
carrying it on `inherits_from` in the ore itself would let a consumer without
the closure know it too.
