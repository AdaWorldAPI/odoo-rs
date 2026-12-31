# Odoo's tables in resident lanes

`crates/od-lanes` places Odoo's PostgreSQL tables in lance-graph's resident
lanes and answers questions about them with Quack. PostgreSQL is the oracle:
what the lanes answer must be what it answers.

```text
PostgreSQL ── catalog, rows as text ──► lance_graph_intake::Table ──► one lane per column
                                                                     │ DT64 binding, read in place
PostgreSQL ◄── COPY text ◄── selection ◄── Quack filter ◄── question ┘
```

- **Class.** A model stands under the classid that OGAR's `OdooPort` has for it:
  the concept on the left, Odoo's `0x0002` on the right. Nothing is minted.
- **Two graphs of a move.** `account.move` has 70 columns and two classids:
  `commercial_document` and `commercial_document_ext`. The codebook
  (`data/codebook.tsv`) says which field belongs to which, and so its table is two
  residents, each with the ids. A column that the codebook does not have is in
  the second.
- **Shape.** The type of a column is what PostgreSQL's catalog says. No table of
  types is written here.
- **Snapshot.** The lanes hold what the caller's transaction sees. It has to be
  `REPEATABLE READ`, and what is compared with the lanes is asked in it too.
- **NULL** is an absent value (presence 0 and value 0). A question is read with
  SQL's three values, and a row is kept when it is true.
- **Join.** A many2one is read through the key map of the other table. No row is
  copied for it.

## Types without a lane

The intake has lanes for `boolean`, integers, texts, `date` and `timestamp` with
whole seconds. It holds other types as the codes of their texts, and a code says
nothing about order or value: `1.0` and `1.00` are two codes of one number. So a
comparison is made once with each text of the codebook, by the rules of the
column's type (`src/order.rs`), and Quack looks for the codes for which it
holds. A sum over such a column has no lane to fold.

| type | compares |
|---|---|
| `numeric`, `double precision` | by value |
| `timestamp` with parts of a second | by time |
| texts | by bytes, if that is the column's collation; else only equal or not |
| `jsonb` | equal or not, its numbers by value |

A comparison is refused where it is not known when values are equal: under a
collation that is not deterministic, and for types such as `json` that
PostgreSQL does not compare either.

## Compared with PostgreSQL

```sh
cargo run -p od-lanes -- "host=… dbname=…"
```

It asks of each table that is placed: all rows; for each column which rows are
NULL, which compare with up to five of its values under `=`, `<>`, `<`, `<=`,
`>` and `>=`, a `NOT … IN … OR …`, and `LIKE` on texts; for each many2one
between placed tables the `LEFT JOIN`; and it writes the rows out as `COPY` text
into a temporary table, which PostgreSQL compares with the original.

On the databases that Odoo made for the 28 seeds of [INVOICES.md](INVOICES.md):

| | asked | rows | differ |
|---|---|---|---|
| whole tables | 280 | 43,343 | 0 |
| questions | 87,187 | 17,316,787 | 0 |
| joins | 700 | 245,653 | 0 |
| written out | 280 | 43,343 | 0 |

## What is not placed

The program lists it (`Slag`):

- A table with more than 253 columns, for which a class has no room. The intake reserves
  64 fields for a table, so one with more, as `res_partner`, is placed in several tiles
  of one class, each with the ids. A question on columns of two tiles is one mask of each.
- `product.product`: OGAR's port has one classid for it and `product.template`,
  and a classid has one basis.
- Models without a classid in OGAR's port: those without a table of their own, and those
  that no compiled method reads.

`od-edit --near` reads from the lanes ([STORAGE.md](STORAGE.md)).
