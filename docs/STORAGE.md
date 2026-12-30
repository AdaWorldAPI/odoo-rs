# Where the records are: hot in lance-graph, cold in PostgreSQL

Odoo keeps its records in PostgreSQL and nowhere else. Here lance-graph's
resident lanes are the hot tier, and PostgreSQL the cold one: either the sink
behind the lanes, or alone, as in Odoo.

```text
                         ┌────────── hot ──────────┐   ┌──── cold ────┐
od-orm ── rows by id ───►│ od-lanes: one lane per  │   │              │
       ── ids by owner ─►│ column, asked by Quack  │──►│  PostgreSQL  │
       ── writes ───────►│ noted: no answer any    │──►│  Odoo's own  │
       ── SQL ──────────►│ more                    │──►│  tables      │
                         └─────────────────────────┘   └──────────────┘
```

| | reads | writes | how |
|---|---|---|---|
| cold alone, as Odoo | PostgreSQL | PostgreSQL | the default |
| hot, with the sink | the lanes, else PostgreSQL | PostgreSQL, noted in the lanes | `od-edit --near` |
| the same, compared | the lanes and PostgreSQL | the same | `od-edit --near=compare` |
| pages, hot | the lanes, else PostgreSQL | PostgreSQL, and the lanes are read again | `ODOO_WEB_STORAGE=lance-graph` |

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

A session itself reads what its snapshot saw, whoever writes meanwhile, as Odoo
does in its `REPEATABLE READ`.

The pages have the lanes one at a time. One that comes meanwhile asks PostgreSQL
alone, and so does every button.

## What is asked of PostgreSQL all the same

- SQL that Odoo's methods write themselves, and searches.
- Many2many lists. They have no class of their own; as relations their place
  would be a cube of `lance-graph-xlog`.
- Models without a classid in OGAR's port. Among the recorded actions of
  `crates/od-invoice/tests` a third of what PostgreSQL is asked is
  about four of them: `res.groups`, `ir.model.data`, `ir.model.fields` and
  `ir.rule`, which hardly ever change.
- `res_partner`, which has more than 64 columns (see [LANES.md](LANES.md); with the
  owner of lance-graph, EXO-657).

## What comes next

1. Changed rows as sparse records beside the lanes, so that a session reads its
   own writes there too. The intake can append rows and delete them, not change
   one.
2. These records appended to Lance, one version for each transaction, and read
   once, when a process starts (lance-graph,
   `split-tunnel-sparse-append-resident-fold.md`). Then the lanes are what is
   true, and PostgreSQL can follow later.
3. Searches and the many2many lists.

Until the second step PostgreSQL is what is true, and the lanes can be thrown
away at any time.
