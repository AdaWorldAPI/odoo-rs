# The generated rules

`crates/od-generated` is what Odoo does with invoices and entries as Rust: 1,368
methods, functions and constants. Nobody wrote it: ruff's
`ruff_python_lower` compiled it from Odoo `9cd6f090`, and `odoo.toml` says which
part. To change it, change that file or the compiler, then:

```sh
ODOO_SRC=<checkout> cargo run -p ruff_python_lower -- ../odoo-rs/odoo.toml   # in ruff
```

The roots in `odoo.toml` are what a user does, as `account.move.action_post`, and
what the ORM calls by itself: the methods that compute, check or invert a field.
The compiler takes along what they reach: `create`, `write` and `unlink` of moves
and their lines, taxes, numbering, hashing, reconciling and reversing, users and
their groups, the methods that every model inherits from `BaseModel`, and classes
that are no models, as `Domain`, `SQL` and `Query`. [INVOICES.md](INVOICES.md)
describes what runs them.

44 more are reached and were not compiled, for example pictures and time zones.
`harvest/lower/odoo.report.json` names them with the reason. One that is called
is an error.

## The tax engine on its own (2026-12-23)

`scripts/oracle/record_tax.py` runs random documents through a live Odoo and
records every structure on the way; `tests/tax_parity.rs` runs the same calls in
Rust. Keys, their order, types and every bit of every float must be the same.

| Run | Documents | Structures | Differences |
| --- | --- | --- | --- |
| committed fixture (seed 1) | 60 | 480 | 0 |
| seed 5 | 1,500 | 12,000 | 0 |

`scripts/oracle/tax_parity.sh [cases] [seed]` repeats this with other seeds.

The documents mix 26 taxes: percent, fixed, division and group; price included
and not; affecting later bases and not; reverse charge, split repartitions,
withholding, cash basis and analytic. They use five currencies with 0, 0.05,
0.01 and 0.001 rounding, both rounding methods, discounts, refunds, amounts set
by hand, cash rounding, and tax lines edited after they were computed. The float
tools are compared on their own over every rounding method.

Of 90 random changes to the generated code, the committed fixture detects 77.
The 13 it misses include defaults of parameters every caller passes, but also
rare branches such as cash rounding in several subtotals.

## The call graph

`harvest/lower` holds the calls the compiler followed, as a store for
`lance-graph-codegraph`. `tests/codegraph.rs` opens it with that reader and
checks that the roots reach exactly the functions that were compiled.
`tests/classes.rs` compares Odoo's own classes with what they give in Odoo.

## Limits

- Recorded on Python 3.12. From 3.12 on `sum` adds floats with compensation, so an
  Odoo on 3.10 or 3.11 can round differently; `Ctx::python_minor` selects it.
- An addon that overrides one of these methods (`l10n_account_withholding_tax`
  does) needs its file in `odoo.toml`. `harvest/lower/odoo.overrides.tsv` lists
  every one in Odoo's tree.
- It reads records through a `Host`. `od-orm` is one, with records in memory,
  which `od-invoice` can fill from PostgreSQL.
- The code is a translation of Odoo's source, so the crate carries Odoo's
  licence, LGPL-3.0, and not this repository's.
