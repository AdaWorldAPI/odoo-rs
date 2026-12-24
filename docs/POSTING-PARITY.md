# Posting parity: `od-posting` against Odoo

`crates/od-posting` posts `account.move` drafts on Odoo's own PostgreSQL
schema. This page says how its results are compared with Odoo's, what was
compared, and what it refuses.

## How it is checked

Odoo 19 (`9cd6f090`) is installed into an empty database and creates drafts
there. The database is cloned twice. Odoo posts the drafts in one clone with
`action_post`, `od-post` posts them in the other, in the same order and the
same batches. Then every row of every table is compared, and so is which posts
were refused.

```bash
export ODOO_SRC=/path/to/odoo ODOO_PY=/path/to/venv/bin/python
export PGHOST=/tmp PGPORT=5433 PGUSER=odoo      # may create databases
scripts/oracle/posting_parity.sh                # or: posting_parity.sh l10n_de
scripts/oracle/posting_race.sh
```

Not compared: `write_date` and `create_date`, and Odoo's chatter
(`mail_message`, `mail_tracking_value`), which `od-posting` does not write.

## What was compared (2026-12-23)

| Run | Posted | Refused by both | Rows | Differences |
| --- | --- | --- | --- | --- |
| `account` | 197 | 15 | 46,091 in 366 tables | 0 |
| `account` + `l10n_de` | 218 | 15 | 53,642 in 378 tables | 0 |

The drafts cover: journal entries, invoices, refunds, bills and receipts;
calendar, March-end and mid-month fiscal years; secured journals with Unicode,
empty labels, notes and three currencies with 0, 2 and 3 decimals; batches out
of date order; names given by hand, and the gaps they leave; journals that start from
eight different name shapes; payment terms with installments; five kinds of
payment reference; and fiscal, sale, purchase, tax and hard lock dates.

`posting_race.sh` lets six `od-post` processes, one Odoo and one process that
takes numbers and aborts work on the same two journals. The numbers have no gap
afterwards, and Odoo's hash integrity check reports the mixed chain as
verified.

`cargo test -p od-posting` needs neither Odoo nor a database. It checks the
numbering and the hash chain against answers recorded from Odoo
(`scripts/oracle/record_*.py`).

## What it refuses

`PostError::Unsupported` names the reason and nothing is written:

- a recurring move;
- a draft reversal of a posted move (Odoo reconciles the two);
- lines an import marked for reconciliation (a matching number `I…`);
- a name whose number has more than nine digits or digits outside ASCII, which
  Odoo reads and this host does not;
- bank statement lines, invoices that are reconciled already, and entries that
  are reconciled already with an exchange difference or a cash basis tax;
- self-billing journals and journals with a sequence regex of their own;
- an invoice to a bank account of the company that is not trusted, unless Odoo's
  own user posts it: Odoo then leaves the account out;
- lock date exceptions, and a foreign-currency entry in a locked period;
- databases with an addon that overrides `_post` or the numbering in a way that
  is not implemented (`OVERRIDING_ADDONS` in `pg.rs`); for `sale`,
  `account_peppol_response`, `account_debit_note` and `account_payment_interco`
  only the moves their override acts on.

Three more need rules that `od-posting` does not have, and `od-invoice` gives
them to it (`od_posting::Drafts`): analytic lines, an invoice in foreign
currency that leaves a locked period, and a customer document without an invoice
date, which gets today's. `od_posting::post` alone refuses all three.

A move that waits for its date (`auto_post` is `at_date`) is posted from that
day on, and refused before it as in Odoo.

It posts as `action_post` does when it is called without a context. The button
in Odoo's form also asks for a distribution to every mandatory analytic plan
(`validate_analytic`); that is not asked here.

The host takes a user id and trusts it: access rights are the caller's to check.

## Use by another ledger

`od_posting::integrity` (canonical record, chained hash) and
`od_posting::sequence` (numbering per period from the last name) know nothing of
a database or of `account.move`. An SAP document number range is a different
rule for the same place: a counter row per company code, range and fiscal year,
locked in the posting transaction.
