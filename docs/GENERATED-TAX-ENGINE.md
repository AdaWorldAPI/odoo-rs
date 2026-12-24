# The generated tax engine

`crates/od-generated` is Odoo's tax engine as Rust. Nobody wrote it: ruff's
`ruff_python_lower` compiled it from Odoo `9cd6f090`, and `odoo.toml` says which
part. To change it, change that file or the compiler, then:

```sh
ODOO_SRC=<checkout> cargo run -p ruff_python_lower -- ../odoo-rs/odoo.toml   # in ruff
```

It computes what an invoice needs from its lines: tax amounts and bases per line,
the rounding over the document, the tax lines with accounts and tags, and the
totals. It also has the methods that keep those lines right when an invoice
changes, and those that reconcile journal items and reverse entries; [INVOICES.md](INVOICES.md)
describes what runs them. 263 functions are reached from the 140 roots, and all
263 were lowered.

## What was compared (2026-12-23)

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

## Limits

- Recorded on Python 3.12. From 3.12 on `sum` adds floats with compensation, so an
  Odoo on 3.10 or 3.11 can round differently; `Ctx::python_minor` selects it.
- Only `account`'s own definitions. An addon that overrides one of these methods
  (`l10n_account_withholding_tax` does) needs its file in `odoo.toml`.
- It reads records through a `Host`. `od-orm` is one, with records in memory,
  which `od-invoice` can fill from PostgreSQL.
- The code is a translation of Odoo's source, so the crate carries Odoo's
  licence, LGPL-3.0, and not this repository's.
