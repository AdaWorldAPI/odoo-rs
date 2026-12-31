# Where the records are: hot in lance-graph, cold in PostgreSQL

Odoo keeps its records in PostgreSQL and nowhere else. Here lance-graph's
resident lanes are the hot tier, and PostgreSQL the cold one: either the sink
behind the lanes, or alone, as in Odoo.

```text
                         ┌────────── hot ──────────┐   ┌──── cold ────┐
od-orm ── rows by id ───►│ od-lanes: one lane per  │   │              │
       ── ids by owner ─►│ column, asked by Quack  │──►│  PostgreSQL  │
       ── a search ─────►│ a mask, then its order  │──►│  Odoo's own  │
       ── writes ───────►│ noted: no answer any    │──►│  tables      │
       ── SQL ──────────►│ more                    │──►│              │
                         └─────────────────────────┘   └──────────────┘
```

| | reads | writes | how |
|---|---|---|---|
| cold alone, as Odoo | PostgreSQL | PostgreSQL | the default |
| hot, with the sink | the lanes, else PostgreSQL | PostgreSQL, noted in the lanes | `od-edit --near` |
| the same, compared | the lanes and PostgreSQL | the same | `od-edit --near=compare` |
| pages, hot | the lanes, else PostgreSQL | PostgreSQL, and the lanes are read again | `ODOO_WEB_STORAGE=lance-graph` |

## What a session knows

A session keeps what it read, computed and is to write by columns too
(`crates/od-orm/src/columns.rs`): a table for each model, a column for each field that
is used, and a word for every 64 records that says which of them have a value there. A
name is a place once it was looked up, in the registry as well. What a change left due is
found along the columns, and only a new record is asked for every field of its model.

## When a row of the lanes is an answer

As long as it is what the transaction sees (`crates/od-lanes/src/near.rs`):

- The lanes hold what a snapshot saw. When a session ends, PostgreSQL says which
  transactions committed since it began. If one of them is not the session's own,
  or one commits before the next session begins, the tables are read again.
- A row that a session wrote is asked of PostgreSQL from then on. A statement
  that does not say which rows it writes makes that so for its whole table, and
  one that is not understood for all.
- A deletion counts for each table that a foreign key changes along with it.
- After 64 rows a table is read again.
- A table with more than 64 columns, as `res_partner` and `res_company`, has a tile for
  each 63 of them and the ids in every tile, all under the class of its model.

A session itself reads what its snapshot saw, whoever writes meanwhile, as Odoo
does in its `REPEATABLE READ`.

The pages have the lanes one at a time. One that comes meanwhile asks PostgreSQL
alone, and so does every button.

## A search is a mask

What Odoo looks for, an access rule or the rows of a list, is a condition on records.
Its compiled code makes that condition and writes it as SQL, here as in Odoo, so none of
its rules is said a second time. `crates/od-lanes/src/search.rs` reads the statement when
it is of one table and has only `IN`, `IS NULL`, `IS TRUE`, comparisons, `AND`, `OR`,
`NOT`, an order by columns, `LIMIT` and `OFFSET`. In the recorded session of
`od-invoice/tests/fixtures` these are nearly all searches of one table.

- The condition becomes one Quack filter, and that a bit for each record. It has the three
  values of SQL. `account.move` has two graphs: a condition on both is one mask of each.
- The order is read from the lanes in place. A column of texts has a rank for each code,
  worked out when somebody sorts by it first.
- PostgreSQL answers where the lanes cannot say the same: a table that the session wrote
  to, a text under a collation other than by bytes, a value of another type than the
  column, and two rows of which the order does not say which is first.

`crates/od-lanes/tests/search_postgres.rs` asks 3,000 random searches of both, and
`scripts/oracle/rules_parity.sh` asks Odoo and `od-edit` what nine users, from the
administrator to one of the portal, find of each model with a class. On a database with
202 moves both found the same in 494 cases, 86,974 records in all, and refused the same in
286. 110 are not answered here, and say so: most for want of the compiled model.

## A many2many list is a step in a cube

The table of a many2many has no class: it is a relation. `crates/od-lanes/src/links.rs`
gives it to `lance-graph-xlog`'s cube, the records of one side in tiles before those of the
other. A list is what one step from the record reaches, forward or back, as a mask. Its order
is that of the model it leads to, read from the lanes of that. PostgreSQL answers when the
session or somebody else wrote to the table, or where that order is not known there.

Texts in another language, and what each company has its own of, are objects in one column.
They are read from the lanes too.

## What a process keeps of the modules, models and rights

Odoo does not ask the database at each request which modules, models, fields, access
rights and rules there are. Its processes keep that and ask one thing: whether one that
changed any of it said so in the `orm_signaling_*` tables (`Registry.check_signaling`).
`crates/od-lanes/src/kept.rs` does the same, whatever `ODOO_WEB_STORAGE` is:

- The answer to a statement is kept when it reads nothing but the tables of
  `data/kept_tables.tsv`, which has for each what in Odoo gives the signal. A
  statement that is not understood is asked again.
- It is an answer for as long as the signals are what they were. They are read in the
  transaction that asks.
- Nothing here writes to these tables, and what would is refused.
- What Odoo clears its caches for is another matter: posting a bill of which only a part is
  deductible adds a group to the user. The session asks PostgreSQL itself from then on, and
  writes the signal with its changes, so that Odoo's processes and the threads here learn
  of it.
- Without the signals, on a database that Odoo 19 did not start on yet, nothing is kept.

The threads of `od-web` that make pages stay, and each keeps the session that it used last
(`crates/od-invoice/src/warm.rs`): what the registry led to, and what Odoo's own methods
cache per process with `ormcache`, such as the groups of a user. It forgets every record,
so each page reads the records anew. Another user, company, day, set of addons or signal
begins a new session, and one that wrote something or failed is not used again. Buttons
and everything that changes a record always have a session of their own.

`od-edit --kept=compare` asks PostgreSQL for each
kept answer too, as does `ODOO_WEB_STORAGE=lance-graph=compare`, and fails where it says
something else. A change that was made in SQL, past Odoo, is seen after the next signal
or a restart, as in Odoo.

## What is asked of PostgreSQL all the same

- SQL that Odoo's methods write themselves, and searches over more than one table.
- Many2many fields that show only what a domain says, which Odoo asks for with a search.

## What comes next

1. Changed rows as sparse records beside the lanes, so that a session reads its
   own writes there too. The intake can append rows and delete them, not change
   one.
2. These records appended to Lance, one version for each transaction, and read
   once, when a process starts (lance-graph,
   `split-tunnel-sparse-append-resident-fold.md`). Then the lanes are what is
   true, and PostgreSQL can follow later.
3. Searches over more than one table.

Until the second step PostgreSQL is what is true, and the lanes can be thrown
away at any time.
