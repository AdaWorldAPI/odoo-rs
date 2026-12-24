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
  Odoo's running registry into `harvest/registry`, and so is which method
  checks a record after which field changed (`@api.constrains`).
- `od-invoice` is the hand-written frame: `create` and `write` of a move and a
  journal item, the order of the context managers in `_sync_dynamic_lines`, and
  the answers to the SQL queries of those methods.

What Odoo does not get right is kept as it is. A discount line, for example,
stays on its old amount when only the price of its line changes, because Odoo
does not declare that dependency.

## What is there and what is not

Each record and each value has a presence bit, as in `lance-graph-quack`.

| Value | Present | Means |
| --- | --- | --- |
| 0 | yes | a zero |
| 0 | no | NULL, which Python reads as 0, `False` or no record |

NULL and zero are different when a change is looked for and when a row is
written: Odoo writes a computed 0.00 over a NULL. A deletion clears the bits and
the values and leaves the record's position in place, so an id is never used
again. In PostgreSQL the row is deleted, because Odoo does that.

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
| seed 51 | 400 | 1,001 | 0 |

Seed 51 was recorded after the last change to the code and agreed on its first
run, as 41 did before the database was added. Before 41, 2,240 other invoices were recorded; the first 1,240 found the
differences that were fixed, and the last 1,000 agreed at once.

`scripts/oracle/invoice_parity.sh [cases] [seed]` repeats this with other seeds.

The invoices are invoices, refunds and receipts of both sides in five currencies,
with 26 taxes, nine payment terms (three with an early payment discount), two
cash roundings, both tax rounding methods, discount accounts, analytic
distributions and partly deductible bills. The changes are a price, a discount,
taxes, a new or removed line, the currency, the date, the payment term and the
cash rounding.

## In PostgreSQL

`od_invoice::pg::create` makes a draft in Odoo's own database from what a user
fills in, `edit` changes one, and the command `od-edit` does both from a shell.
`post` posts drafts: `od-posting` numbers and hashes them, and Odoo's compiled
rules give a draft its new date when its period is locked, its totals as a
posted move and its analytic lines. `edit` reads the draft with what it refers to,
changes it as above, and writes back what became different, in one transaction.

`reset` makes a posted or cancelled invoice a draft again, and `cancel` cancels
one. `edit` takes those too. Odoo then has more rules, and they are here:

- Of a posted invoice, the lines, dates, partner, currency, payment term and
  cash rounding are fixed. The rest can change, but not when that changes a
  journal item of a closed period.
- Nothing leaves `posted` in a closed period.
- A draft that was posted once keeps its number and its journal. One that only
  has a number may go to another journal if it is the first of its period, and
  loses the number.
- A number that is given up, and a draft between two posted invoices, mark the
  gap they make, on the invoice and on its neighbours.

`reconcile` matches journal items with each other, as `account.move.line.reconcile`
does. Which item meets which, the partial and full reconciles, the residuals,
the payment state and the exchange difference are Odoo's own methods. By hand
are the matching numbers, which Odoo asks SQL for, and the order of the steps.
What is reconciled with the items already, near or far, is read with them. The
exchange difference entry is a new move, which `od-posting` numbers and posts
once it is stored.

`unreconcile` undoes that, as `remove_move_reconcile` does. An exchange
difference entry is reversed then: `_reverse_moves` and `copy_data` are Odoo's
own, `od-posting` posts the copy, and the two are reconciled. An invoice that is
reset keeps its reconciliation. It goes when an amount, a date, a currency or an
account of a reconciled item changes, and when the invoice is cancelled.

An assignment such as `line.balance = x` is a `write` in Odoo, except in the
method that computes the field, and `od-orm` treats it so where a model has
rules for `write`.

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
numbers have the same value. Some numbers are NULL before, as an import or an
older version leaves them. Some changes are wrong on purpose, and what Odoo
refuses must be refused here with the same message.

| Seed | Invoices | Changed | Created | Refused | Rows compared | Differences |
| --- | --- | --- | --- | --- | --- | --- |
| 3 | 60 | 151 | 56 | 27 | 39,453 | 0 |
| 4 | 150 | 383 | 138 | 79 | 42,820 | 0 |
| 201 | 100 | 243 | 95 | 47 | 41,253 | 0 |
| 202 | 100 | 239 | 95 | 47 | 40,981 | 0 |
| 24–27, with lock dates and bills without a date | 240 | 586 | 223 | 131 | 158,896 | 0 |

Seeds 3 and 4 also found the differences that were fixed. 201, 202 and 24–27 were made
afterwards and agreed on their first run.

Numbers can differ in trailing zeros (`634.60` and `634.600`): Odoo writes an
amount again when the currency changes, even if its value stays.

Creating, changing and posting in one run, on seeds made after the last change:

| Seeds | Invoices | Changed | Created | Posted together | Refused | Rows compared | Differences |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 34–36, 211 | 280 | 703 | 261 | 85 | 266 | 159,194 | 0 |

And with what follows posting: a reset, a cancellation, changes to posted,
cancelled and once posted invoices, another journal, closed periods, and
posting without a date or before the day it waits for:

| Seeds | Changed | Created | Posted together | Reset | Cancelled | Refused | Rows compared | Differences |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 401–404 | 1,531 | 323 | 154 | 142 | 125 | 721 | 161,692 | 0 |
| 405–408 | 881 | 188 | 100 | 106 | 85 | 455 | 155,825 | 0 |

Seed 404 found one difference, which was fixed: a refused posting had used up
the ids of its analytic lines. Seed 405 found another: the date of a posted
invoice must fit its number. The others agreed on their first run. Thirteen of
these rules were switched off one at a time, and each time the comparison failed.

And with journal items reconciled: an invoice with its refund, and random items
of one account, some of them several times and in different currencies. The
company has an exchange journal in four of five runs, and in the others both
sides must refuse:

| Seeds | Reconciled | Rows compared | Differences |
| --- | --- | --- | --- |
| 541–544 | 91, with 11 exchange entries | 159,454 | 0 |
| 551–554 | 93 | 154,750 | 0 |
| 561 | 32 | 38,863 | 0 |

These seeds were made after the last change and agreed on their first run.
Fourteen rules of reconciling were switched off one at a time on 551–554. Ten
made the comparison fail. Four did not: adding amounts exactly, leaving out
counterparts in the same move, the order in which several new items get their
values, and bringing the lines of the invoice up to date afterwards. No case
here needs them.

Undoing, and changing, cancelling and posting reconciled invoices:

| Seeds | Reconciled | Undone | Rows compared | Differences |
| --- | --- | --- | --- | --- |
| 571–574 | 103 | 32 | 153,518 | 0 |
| 581–584 | 84 | 22 | 153,637 | 0 |
| 591–594 | 90 | 22 | 154,717 | 0 |
| 611–614 | 103 | 29 | 155,301 | 0 |
| 621–624 | 104 | 31 | 155,375 | 0 |

Seeds 621–624 were made after the last change and agreed on their first run.
Seed 613 had found one difference, which was fixed: each group of entries that
Odoo posts together gets its numbers as a group. Seed 572 had found another: an
exchange entry that gives up its name while it is a draft leaves a gap.

Twelve rules of undoing were switched off one at a time on 582, 584, 592 and 594.
Eight made the comparison fail. Four did not: changing the account of all
reconciled lines together, counting exchange entries again on partner ranks,
reversing without bringing the lines up to date, and the gap of an exchange
entry. Only seed 572 shows the last one.

## Limits

- One company, no fiscal position. Reversing an invoice and paying it are not here.
- Items of a payment or a bank statement line, and items with a tax that is due
  on payment, are not reconciled here.
- An invoice with a PDF, or one that recurs, is not reset.
- What the database refuses, and not Odoo's code, is not compared.
- A change of the state, the name, the tax totals or a file is refused.
- An exception to a lock date is refused when the date is locked.
- An edit writes no chatter, and reads all taxes, accounts and currencies of
  the company each time.
- Only `account`'s methods and fields. A field, default or method that is not
  known is an error that names it, never a guess.
- About a quarter of a second per invoice in a debug build. Marking what depends
  on a change searches all records of a model.
- `od-generated` translates Odoo's source, so it and `od-invoice`, which links
  it, are LGPL-3.0-only. `od-orm` is Apache-2.0 like the rest.
