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

## In PostgreSQL

`od_invoice::pg::edit` changes a draft in Odoo's own database, and the command
`od-edit` does it from a shell. It reads the draft with what it refers to,
changes it as above, and writes back what became different, in one transaction.

- `src/rows.tsv` says which rows are read. Columns, their types and the tables
  of many2many fields come from the registry. A list that was not read
  completely is an error when a rule asks for it, never a short list.
- `src/refused.tsv` says which drafts are left alone, for example one with a
  fiscal position.
- A stored field that is due to be computed by a method that is not compiled is
  an error, and nothing is written.

`scripts/oracle/edit_parity.sh [invoices] [seed]` lets Odoo and `od-edit` make
the same changes in two copies of a database and compares all 378 tables, less
Odoo's chatter and the times of writing. Row ids must be the same too, and
numbers have the same value.

| Seed | Invoices | Changes | Rows compared | Differences |
| --- | --- | --- | --- | --- |
| 101 | 300 | 615 | 43,243 | 0 |
| 102 | 300 | 604 | 43,756 | 0 |

Numbers can differ in trailing zeros (`634.60` and `634.600`): Odoo writes an
amount again when the currency changes, even if its value stays.

## Limits

- Drafts only, one company and one partner without a fiscal position. Resetting
  a posted invoice, reversing and paying one are not here.
- Odoo itself refused about 7% of the random invoices, and some changes. Those
  are not recorded, so whether they are refused here too is not checked.
- The caller gives a new invoice and its lines with their defaults filled in.
  The comparison takes them from Odoo, so how Odoo chooses them is not checked.
- A new invoice is made in memory only. PostgreSQL has the changes to an
  existing one, and `od-posting` posts it.
- An edit writes no chatter, and reads all taxes, accounts and currencies of
  the company each time.
- Only `account`'s methods and fields. A field, default or method that is not
  known is an error that names it, never a guess.
- About a quarter of a second per invoice in a debug build. Marking what depends
  on a change searches all records of a model.
- `od-generated` translates Odoo's source, so it and `od-invoice`, which links
  it, are LGPL-3.0-only. `od-orm` is Apache-2.0 like the rest.
