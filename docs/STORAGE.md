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

- SQL that Odoo's methods write themselves, and searches.
- Many2many lists. They have no class of their own; as relations their place
  would be a cube of `lance-graph-xlog`.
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
