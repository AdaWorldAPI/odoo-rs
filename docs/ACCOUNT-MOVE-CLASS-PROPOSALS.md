# `account.move` class proposals from the pinned ruff ore

Status: inert proposals over one source file. No classid is minted, nothing is
registered in DT64, and no Rust is generated from them. They are not a compiled,
generated or verified Odoo class.

## Chain

```
Odoo 19.0 9cd6f090, addons/account/models/account_move.py (sha256 9d15996a…)
  -> ruff_python_spo + ruff_spo_triplet::expand          (ruff ad0f825b)
  -> data/account_move.9cd6f090.ore.ndjson               (3,079 triples)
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

Regenerate:

```sh
python3 scripts/oracle_from_erp_rs.py /path/to/erp-rs data/account_move.posting.oracle.json
ODOO_SRC=/path/to/odoo@9cd6f090 cargo run -p od-ontology --features cli --bin od-ore-harvest
REQUIRE_SOURCES=1 ODOO_SRC=/path/to/odoo@9cd6f090 cargo test -p od-ontology --test odoo_class_proposer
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

## Crosswalk

| | |
| --- | --- |
| Fields of `account_move` | 143 |
| `emitted_by` / `writes_field` triples onto them | 94 / 111 (the other four `writes_field` triples name `display_name` and `access_url`, which the ore does not declare as fields, and the paths `invoice_line_ids.price_unit` and `line_ids.quantity`) |
| Distinct emitters kept | 205; 91 fields have two or more |
| `inherits_from` edges | 6, every kind `Unknown` |
| Typed slag | 43: 12 below, one own-method entry and 30 unresolved reads (see Reads) |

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
- `InheritKindNotWitnessed` (6): `inherits_from` does not say `_inherit` or
  `_inherits`. ruff's Odoo frontend reads `_inherit` only and does not harvest
  `_inherits` at all, so a delegation is absent rather than merged, and the kind
  of what is present is still not in the data.
- `CallNotEmitted`: `action_post` calls `self._post(soft=False)` (lines
  6230-6251). ruff emitted `action_post reads_field _post` for the attribute
  access, and no call.
- `WriteNotEmitted`: `_post` sets `state` to `posted` through
  `to_post.write({...})` (lines 5601-5846).

## Reads

ruff records every attribute load on a bound recordset as `reads_field`, so
the 1,208 `reads_field` triples are not all field reads. The crosswalk gives
each one kind (`ReadKind`), and the kinds sum to 1,208:

| Kind | Reads | Example |
| --- | --- | --- |
| field of `account_move` | 519 | `currency_id`; `line_ids.mapped` reduces to `line_ids` |
| automatic field (`id`, `display_name`, the access-log fields) | 21 | `id` |
| path through a field | 87 | `line_ids.balance` |
| method of `account_move` | 239 | `action_post` loading `self._post` |
| `BaseModel` name | 303 | `env`, `mapped`, `filtered`, `env.user` |
| unresolved | 39 | `message_post` |

A declared method named like an ORM verb stays the model's own method
(`account_move` overrides `create`, `write`, `unlink` and `copy`). The 39
unresolved reads name 30 targets, each one `ReadTargetNotInFile` slag that
lists its readers: mixin members (`sequence.mixin`, `mail.thread`,
`portal.mixin`, the attachment import mixin) and `payment_ids`,
`statement_line_ids`. The ore does not say which base declares them, so they
are not reclassified; the remedy is to harvest the inherited models' source.
The 239 own-method reads are one `SelfCallNotExpanded` entry: ruff records
these calls in `Function::self_calls`, and `ruff_spo_triplet::expand` does not
emit them.

Cross-checks (`tests/ore_reads.rs`, `tests/dt64_census.rs`):

- The `CallNotEmitted` slag's near miss, `action_post reads_field _post`, is an
  own-method read.
- Every `self_calls` edge ruff resolves to a method of the class (232) is an
  own-method read of its caller. The other 7 own-method reads are loads that
  are not direct calls on the own recordset.
- With `field_reads` (own-method and ORM reads set aside, unresolved reads
  kept) and the automatic fields added to the field basis, the DT64 census
  registers 283 of 360 defs, against 83 without. The rest are refused on a
  relation path (21), an unresolved name (18, each one a `ReadTargetNotInFile`
  target), a `depends_on` path (18) or an unported guard (20). `action_post`,
  `create` and `_check_balanced` register; `_post` is refused on
  `message_post`.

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
Inheritance kind needs `_inherits` harvested and the declaration kind carried on
`inherits_from`.
