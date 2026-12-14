# G5c witness: `account.move._compute_auto_post_until`

One bounded computation, taken from the pinned source to a proposed native
binding. Nothing here executes it, and nothing is registered. The facts are
pinned in `crates/od-ontology/tests/g5c_auto_post_until.rs`.

## Source (Odoo `9cd6f090`, `addons/account/models/account_move.py`)

```python
auto_post_until = fields.Date(..., compute='_compute_auto_post_until',
                              store=True, readonly=False)   # :305-309

@api.depends('auto_post')                                    # :878
def _compute_auto_post_until(self):
    for record in self:
        if record.auto_post in ('no', 'at_date'):            # :881
            record.auto_post_until = False                   # :882
```

`auto_post` is a not-null selection: `no`, `at_date`, `monthly`, `quarterly`,
`yearly` (`:294-302`).

## Dependency witness

| Fact | Value | Evidence |
|---|---|---|
| Reads | `auto_post` | ore `reads_field`; method census |
| Writes | `auto_post_until` | ore `writes_field`; method census |
| Declared dependency | `auto_post` (no paths) | ore `depends_on`, agrees with the read |
| Calls | none | method census |
| Positions | `auto_post` = page-1 code 39, `auto_post_until` = page-1 code 40 | `data/codebook.tsv` |
| OGAR class | `field_transform` | `ogar_vocab::effect_class::classify` |
| Ledger | missing native contract | `behaviour_ledger` (G5b) |

Declared dependencies and observed reads agree exactly, and the method has no
calls, so it is self-contained.

## Proposed binding (ON / WHEN / DO)

- **ON**: the `account.move` ClassView, page-1 basis (`account_move.field`).
  The method reads position 39 and writes position 40, both on the one basis
  a mask can address today (EXO-619 does not block it).
- **WHEN**: two parts, kept apart.
  - Trigger: an LG flow trigger-table row (EXO-573), field mask `{39}`, phase
    "on modify", read from the `BatchWriter` cast as `trigger mask ∩ the writing
    method's write set` (EXO-583). Writers of `auto_post` in this file are
    `_post` and `button_cancel`.
  - Guard: `auto_post ∈ {no, at_date}`. That is two equality compares on a
    `u8` code lane, ORed into one mask. It is two-valued, which is all WHEN
    supports today (EXO-289). `auto_post` is not null, so no unknown case
    arises.
- **DO**: one `F###` method on `account.move` that clears position 40 under
  the guard mask. In the field's other rows it writes nothing: the field is
  `readonly=False`, so a user's value survives when the guard is false.

## Gaps (recorded, not simulated)

1. **Missing native contract.** OGAR classes the method `field_transform`.
   F000 refuses it, and the derived-value lowering path that EXO-289 calls for
   does not exist. A masked clear through the gate (`commit_via`) would
   express it as a write, but no such registration exists in odoo-rs.
2. **Missing source evidence: the guard.** The ore records the write as an
   unconditional `writes_field`. The `in ('no', 'at_date')` guard at `:881`
   is not in the harvest, so a binding built from the ore alone would clear
   the field on every row. The guard has to come from the producer. It is in
   the same class as EXO-621, but no ruff change is requested yet.
3. **Missing source evidence: the code space.** `auto_post` is typed
   `selection`, but its value list is not in the ore. EXO-471 needs a code's
   kind and values registered with the class before `no` / `at_date` can be
   compared as codes.

Execution stays separate. Once 1–3 are closed, the falsifier is a fold over
a population with all five selection values. Positions 40 under
`no` / `at_date` become null; every other row keeps its value.
