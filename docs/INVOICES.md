# Invoices

`crates/od-invoice` creates and edits draft invoices as Odoo does. A user gives
an invoice its lines; Odoo adds the tax, cash rounding, discount, early payment,
non-deductible and payment term lines, and keeps them right through every later
change.

Three crates share the work:

- `od-generated` has Odoo's own methods, compiled from its source
  ([GENERATED-TAX-ENGINE.md](GENERATED-TAX-ENGINE.md)).
- `od-orm` holds the records and follows Odoo's ORM: computed fields, what
  depends on them, related fields, one2many, rounding of amounts, inverse
  methods. Which fields exist and what they depend on is data, exported from
  Odoo's running registry into `harvest/registry`.
- `od-invoice` is the hand-written frame: `create` and `write` of a move and a
  journal item, the order of the context managers in `_sync_dynamic_lines`, and
  the answers to two SQL queries.

What Odoo does not get right is kept as it is. A discount line, for example,
stays on its old amount when only the price of its line changes, because Odoo
does not declare that dependency.

## What was compared (2026-12-23)

`scripts/oracle/record_invoices.py` creates random invoices in a live Odoo,
changes each up to three times, and records every journal item and total after
every step. `tests/invoice_parity.rs` does the same here. A state agrees when 33
fields of every line, in order, and 14 of the move are the same, floats to the
last bit.

| Recording | Invoices | States | Differences |
| --- | --- | --- | --- |
| seed 1, the committed fixture | 40 | 95 | 0 |
| seed 41 | 1,000 | 2,384 | 0 |

Seed 41 was recorded after the last change to the code and agreed on its first
run. Before it, 2,240 other invoices were recorded; the first 1,240 found the
differences that were fixed, and the last 1,000 agreed at once.

`scripts/oracle/invoice_parity.sh [cases] [seed]` repeats this with other seeds.

The invoices are invoices, refunds and receipts of both sides in five currencies,
with 26 taxes, nine payment terms (three with an early payment discount), two
cash roundings, both tax rounding methods, discount accounts, analytic
distributions and partly deductible bills. The changes are a price, a discount,
taxes, a new or removed line, the currency, the date, the payment term and the
cash rounding.

## Limits

- Drafts only, one company and one partner without a fiscal position. Resetting
  a posted invoice, reversing and paying one are not here.
- Odoo itself refused about 7% of the random invoices, and some changes. Those
  are not recorded, so whether they are refused here too is not checked.
- The caller gives a new invoice and its lines with their defaults filled in.
  The comparison takes them from Odoo, so how Odoo chooses them is not checked.
- In memory. Rows are neither read from nor written to PostgreSQL yet;
  `od-posting` posts what Odoo wrote.
- Only `account`'s methods and fields. A field, default or method that is not
  known is an error that names it, never a guess.
- About a quarter of a second per invoice in a debug build. Marking what depends
  on a change searches all records of a model.
- `od-generated` translates Odoo's source, so it and `od-invoice`, which links
  it, are LGPL-3.0-only. `od-orm` is Apache-2.0 like the rest.
