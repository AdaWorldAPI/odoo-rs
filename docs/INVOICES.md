# Invoices

`crates/od-invoice` does in an Odoo database what a user does with invoices and
entries: create, change, post, reset, cancel, reverse, reconcile and undo a
reconciliation, pay them with the wizard, and make, change, confirm, cancel and
delete payments. The database is Odoo's own, and afterwards it holds what Odoo
would have written.

None of Odoo's accounting rules are written here. `od-generated` has them,
compiled from Odoo's source ([GENERATED-TAX-ENGINE.md](GENERATED-TAX-ENGINE.md)),
from `account.move.action_post` down to what every model inherits from
`BaseModel`. The crates around it stand for what is below that:

- `od-orm` is the ORM: records and their fields, what a change makes due, when
  that is computed and written, and `create`, `write` and `unlink` below the
  models' own. A search is Odoo's own code down to the SQL that it asks. Which fields exist, what they depend on and which method checks
  them is data, exported from Odoo's running registry into `harvest/registry`.
- `od-invoice` runs an action: which Odoo method it is, in a transaction of its
  own, and what is refused beforehand. `harvest/i18n.tsv` has Odoo's
  translations of the texts in the compiled code.

## What is still written by hand

[`harvest/lower/odoo.boundary.tsv`](../harvest/lower/odoo.boundary.tsv) has a row
for each method that Odoo's source defines and something here answers. The
compiler makes the list and stops when a reason is missing:

| Kind | What |
| --- | --- |
| `INSTEAD` | the slice has it, with the reason why it is not used |
| `ORM`, `SQL`, … | the layer of Odoo that defines it: `od-orm` answers |
| `BY_HAND` | what the runtime has a copy of, as `BaseModel.mapped` |

The largest pieces are the fields' conversions, and `create`, `write`, `copy` and
flushing. `[boundary.members]` in `odoo.toml` names what is not compiled of the
fields' classes.

Other addons override some of the compiled methods.
`harvest/lower/odoo.overrides.tsv` lists every such definition in Odoo's tree.
When a database has an addon installed that has one and
`crates/od-invoice/src/reviewed.tsv` does not say why it changes nothing, nothing
is done. `refused.tsv` has the conditions under which an addon's rule matters, and
the few cases of `account` that are not here.

## Presence

Each record and each value has a presence bit, as in `lance-graph-quack`.

| Value | Present | Means |
| --- | --- | --- |
| 0 | yes | a zero |
| 0 | no | NULL, which Python reads as 0, `False` or no record |

NULL and zero are different when a change is looked for and when a row is
written: Odoo writes a computed 0.00 over a NULL. A deletion clears the bits and
the values and leaves the record's position in place, so an id is never used
again. In PostgreSQL the row is deleted, because Odoo does that.

## The command

```sh
od-edit "<connection string>" <user id> <Python 3 minor> <actions>
```

`actions` has a JSON array on each line, as `Action::parse` reads it:
`["post", [7, 8]]`, `["reset", [7]]`, or `[7, {"ref": "x"}, [["update", 12, {"discount": 5}]]]`
for a change, or `["pay", [7], {"amount": 50}]`. Each is a transaction of its own, `REPEATABLE READ`, as in Odoo. The
answer is `done` with the ids, `refused` with Odoo's message, or `unsupported`
with what is not here. After the last two nothing is written.

## What was compared (2026-12-24)

`scripts/oracle/edit_parity.sh [invoices] [seed]` lets Odoo and `od-edit` do the
same actions in two copies of a database and compares what was refused, word for
word, and every row of every table with every id, less Odoo's chatter and the
times of writing. Numbers have the same value; their trailing zeros can differ.

| Seeds | Actions | Done | Refused, same message | Rows compared | Differences |
|---|---|---|---|---|---|
| 23 | 18,290 | 13,944 | 4,346 | 927,952 | 0 |

The longest has 3,090 actions, and each comparison is of 378 tables. 903 of the
actions are on payments: 414 times the wizard and 489 times a payment itself.

The actions are random: invoices, refunds and receipts of both sides and journal
entries in five currencies, with 26 taxes, nine payment terms, cash rounding, both
tax rounding methods, analytic distributions and partly deductible bills. Lines
and prices change, invoices are posted together, reset, cancelled and changed
after that, reversed with the wizard, and reconciled, several times and across
currencies. The wizard pays one invoice or several, in part, too much, in another
currency or with a write-off, and payments are made without an invoice, changed,
confirmed, reset, cancelled and deleted. In some seeds most taxes are due on
payment, or fiscal positions replace taxes and accounts, or partners read French,
Dutch or no language at all (`EDIT_DUE`, `EDIT_POSITIONS` and `EDIT_LANGUAGES` in
`edit_seed.py`). Periods are closed. Many actions are wrong on
purpose, and some columns are NULL as an import leaves them.

`cargo test -p od-invoice` needs neither Odoo nor a database:
`tests/transcript.rs` replays recorded actions with every question that they ask
the database and its answer. `od-edit --record` writes such a file.

[POSTING-PARITY.md](POSTING-PARITY.md) has the comparisons of posting alone.

## Limits

- A company without branches, and a user who reads English. Partners can read
  other languages; a date or a list in a message in one is an error.
- Bank statements and payments through a payment provider have not been compared.
  The last are refused.
- Writing a note with text on an invoice, also the company's default terms, is
  refused: Odoo cleans the HTML with lxml.
- A stored text that has translations is read and never changed.
- Nothing is written to the chatter. The rank of a partner is raised in the same
  transaction, which Odoo does after it.
- Who may do what is the caller's to check.
- What the database refuses, and not Odoo's code, is not compared.
- A field, default or method that is not known is an error that names it, never a
  guess. So is a stored field that is due and whose method is not compiled.
- `od-generated` translates Odoo's source, so it and `od-invoice`, which links
  it, are LGPL-3.0-only. `od-orm` is Apache-2.0 like the rest.
