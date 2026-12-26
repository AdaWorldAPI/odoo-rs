# Posting: `od-edit` against Odoo

Posting is Odoo's own `action_post`, compiled: the checks, the numbers and their
gaps, payment references, the hash chain of secured journals, analytic lines and
what is reconciled along the way. Before it was a crate written by hand,
`od-posting`, which is gone. This page says how posting alone is compared; for
everything else see [INVOICES.md](INVOICES.md).

## How it is checked

Odoo 19 (`9cd6f090`) is installed into an empty database and creates drafts
there. The database is cloned twice. Odoo posts the drafts in one clone and
`od-edit` in the other, in the same order and the same batches. Then every row of
every table is compared, and every refusal, word for word.

```bash
export ODOO_SRC=/path/to/odoo ODOO_PY=/path/to/venv/bin/python
export PGHOST=/tmp PGPORT=5433 PGUSER=odoo      # may create databases
scripts/oracle/posting_parity.sh                # or: posting_parity.sh l10n_de
scripts/oracle/posting_race.sh
```

Not compared: `write_date` and `create_date`, and of a message of the chatter
its id among mail servers and the time it was said at. The chatter itself is
written and compared ([INVOICES.md](INVOICES.md)).

## What was compared (2026-12-26)

| Database | Posted | Refused, same message | Rows compared | Tables | Differences |
|---|---|---|---|---|---|
| `account` | 207 | 15 | 47,457 | 370 | 0 |
| `l10n_de` | 228 | 15 | 55,169 | 382 | 0 |

The drafts cover: journal entries, invoices, refunds, bills and receipts;
calendar, March-end and mid-month fiscal years; secured journals with Unicode,
empty labels, notes and three currencies with 0, 2 and 3 decimals; batches out
of date order; names given by hand, and the gaps they leave; journals that start from
eight different name shapes; payment terms with installments; five kinds of
payment reference; fiscal, sale, purchase, tax and hard lock dates; and what the
crate before refused: recurring entries, reversals, lines that an import marked
for reconciliation, digits outside ASCII and numbers of ten digits.

`posting_race.sh` lets six `od-edit` processes, one Odoo and one process that
takes numbers and aborts work on the same two journals. The numbers have no gap
afterwards, and Odoo's hash integrity check reports the mixed chain as
verified. A process that loses a race gets PostgreSQL's serialization error and
asks again, as Odoo's own requests do.

## Use by another ledger

The numbers and the chain are Odoo's methods on `sequence.mixin` and
`account.move`. An SAP document number range is a different rule for the same
place: a counter row per company code, range and fiscal year, locked in the
posting transaction. What carries over to it is the way: the rule compiled from
where it is defined, the boundary as a list, and the comparison of every row.
