//! Places the tables of an Odoo database in lanes and compares each answer
//! with PostgreSQL's.
//!
//! ```text
//! od-lanes "<connection string>"
//! ```
//!
//! It asks of each table that is placed: all its rows; for each column, which
//! rows are NULL and which compare with values of it; for each many2one between
//! placed tables, the join; and it writes the rows out as `COPY` text into a
//! temporary table, which PostgreSQL compares with the original. The exit
//! status is 1 when an answer differs.

use std::collections::BTreeSet;
use std::io::Write;
use std::process::ExitCode;

use lance_graph_intake::pg::{write_selection, CopyText};
use od_lanes::{
    ident, listed, literal, models, rows, table_of, Lanes, Op, Order, Refused, Resident, Test,
};
use postgres::{Client, IsolationLevel, NoTls, Transaction};

type Row = Vec<Option<String>>;

#[derive(Default)]
struct Tally {
    asked: usize,
    kept: usize,
    wrong: usize,
}

impl Tally {
    fn compare(&mut self, what: &str, found: &[Row], wanted: &[Row]) {
        self.asked += 1;
        self.kept += wanted.len();
        if found != wanted {
            self.wrong += 1;
            let n = found.iter().zip(wanted).take_while(|(a, b)| a == b).count();
            println!(
                "DIFFERS {what}: {} rows, PostgreSQL {}",
                found.len(),
                wanted.len()
            );
            println!(
                "  first at {n}: {:?}, PostgreSQL {:?}",
                found.get(n),
                wanted.get(n)
            );
        }
    }
}

const OPS: [Op; 6] = [Op::Eq, Op::Ne, Op::Lt, Op::Le, Op::Gt, Op::Ge];

/// The ids of the rows that are kept.
fn ids(resident: &Resident, all: &[Row], id: usize, test: &Test) -> Result<Vec<Row>, Refused> {
    let kept = resident.keep(test)?;
    let row = |(p, row): (usize, &Row)| {
        (kept[p / 64] >> (p % 64) & 1 == 1).then(|| vec![row[id].clone()])
    };
    Ok(all.iter().enumerate().filter_map(row).collect())
}

/// Values to compare a column with: some that it has, from the whole table.
fn values(all: &[Row], k: usize) -> Vec<String> {
    let distinct: BTreeSet<&String> = all.iter().filter_map(|row| row[k].as_ref()).collect();
    let step = distinct.len().div_ceil(5).max(1);
    distinct.into_iter().step_by(step).cloned().collect()
}

fn ask(
    tx: &mut Transaction<'_>,
    r: &Resident,
    all: &[Row],
    tally: &mut Tally,
) -> Result<(), String> {
    let table = ident(&table_of(&r.model));
    let id = r
        .columns
        .iter()
        .position(|c| c.name == "id")
        .ok_or("no id")?;
    let mut put = |test: &Test, sql: &str, tally: &mut Tally| -> Result<(), String> {
        let found = ids(r, all, id, test).map_err(|e| format!("{} {test:?}: {e:?}", r.model))?;
        let statement = format!("SELECT id FROM {table} WHERE {sql} ORDER BY id");
        let wanted = rows(tx, &statement).map_err(|e| format!("{statement}: {e}"))?;
        tally.compare(&statement, &found, &wanted);
        Ok(())
    };
    for (k, column) in r.columns.iter().enumerate() {
        let (name, quoted) = (&column.name, ident(&column.name));
        put(
            &Test::Null(name.clone()),
            &format!("{quoted} IS NULL"),
            tally,
        )?;
        let of = |v: &str| format!("{}::{}", literal(v), column.ty);
        if column.order == Order::Unknown {
            continue;
        }
        let some = values(all, k);
        let ordered = !matches!(column.order, Order::Json | Order::None | Order::Unknown)
            || matches!(&*column.ty, "integer" | "bigint" | "smallint");
        for value in &some {
            for op in OPS.iter().take(if ordered { 6 } else { 2 }) {
                let test = Test::Is(name.clone(), *op, value.clone());
                put(
                    &test,
                    &format!("{quoted} {} {}", op.sql(), of(value)),
                    tally,
                )?;
            }
        }
        if !some.is_empty() {
            let set: Vec<String> = some.iter().map(|v| of(v)).collect();
            let test = Test::In(name.clone(), some.clone());
            // Where nothing is known about NULL, `NOT` knows nothing either.
            let test = Test::Any(vec![
                Test::Not(Box::new(test)),
                Test::Is(name.clone(), Op::Eq, some[0].clone()),
            ]);
            let sql = format!(
                "NOT {quoted} IN ({}) OR {quoted} = {}",
                set.join(", "),
                of(&some[0])
            );
            put(&test, &sql, tally)?;
        }
        if column.ty.starts_with("character varying") || column.ty == "text" {
            for value in some.iter().take(3) {
                let part: String = value.chars().skip(1).take(3).collect();
                let pattern = format!("%{}%", part.replace(['\\', '%', '_'], "_"));
                let sql = format!("{quoted} LIKE {}", literal(&pattern));
                put(&Test::Like(name.clone(), pattern), &sql, tally)?;
            }
        }
    }
    Ok(())
}

/// The many2one columns between two tables: column, table.
fn foreign(tx: &mut Transaction<'_>, table: &str) -> Result<Vec<(String, String)>, String> {
    let sql = format!(
        "SELECT a.attname, f.relname FROM pg_constraint c \
           JOIN pg_class t ON t.oid = c.conrelid JOIN pg_class f ON f.oid = c.confrelid \
           JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = c.conkey[1] \
          WHERE c.contype = 'f' AND cardinality(c.conkey) = 1 AND t.relname = {} \
            AND t.relnamespace = current_schema()::regnamespace AND f.relnamespace = t.relnamespace \
          ORDER BY a.attname",
        literal(table),
    );
    let pair = |row: Row| Some((row.first()?.clone()?, row.get(1)?.clone()?));
    let rows = rows(tx, &sql).map_err(|e| e.to_string())?;
    Ok(rows.into_iter().filter_map(pair).collect())
}

fn write_out(
    tx: &mut Transaction<'_>,
    r: &mut Resident,
    ids: &[u64],
    tally: &mut Tally,
) -> Result<(), String> {
    let (table, columns) = (ident(&table_of(&r.model)), listed(&r.columns, ""));
    let kept = r.select(ids).map_err(|e| format!("{e:?}"))?;
    let mut sink = CopyText::new();
    write_selection(&r.table, &kept, &mut sink).map_err(|e| format!("{e:?}"))?;
    let run = |tx: &mut Transaction<'_>| -> Result<Vec<Row>, postgres::Error> {
        let empty = format!("SELECT {columns} FROM {table} WHERE false");
        tx.batch_execute(&format!("CREATE TEMP TABLE od_lanes_out AS {empty}"))?;
        let mut copy = tx.copy_in("COPY od_lanes_out FROM STDIN")?;
        copy.write_all(&sink.out).expect("the connection takes it");
        copy.finish()?;
        let found = rows(tx, "SELECT o::text FROM od_lanes_out o ORDER BY id")?;
        tx.batch_execute("DROP TABLE od_lanes_out")?;
        Ok(found)
    };
    let found = run(tx).map_err(|e| format!("{table}: {e}"))?;
    let of = format!("SELECT {columns} FROM {table}");
    let wanted = rows(tx, &format!("SELECT o::text FROM ({of}) o ORDER BY id"));
    let wanted = wanted.map_err(|e| e.to_string())?;
    tally.compare(&format!("{table} written out"), &found, &wanted);
    Ok(())
}

fn run(url: &str) -> Result<bool, String> {
    let mut client = Client::connect(url, NoTls).map_err(|e| e.to_string())?;
    // The lanes and what they are compared with are of one snapshot.
    let of_one = client.build_transaction();
    let of_one = of_one.isolation_level(IsolationLevel::RepeatableRead);
    let mut tx = of_one.start().map_err(|e| e.to_string())?;
    let names: Vec<&str> = models().collect();
    let mut lanes = Lanes::read(&mut tx, &names).map_err(|e| e.to_string())?;
    for slag in &lanes.slag {
        println!("{slag:?}");
    }
    let (mut whole, mut asked, mut joined, mut written) = (
        Tally::default(),
        Tally::default(),
        Tally::default(),
        Tally::default(),
    );
    for r in &lanes.residents {
        let table = table_of(&r.model);
        let wanted = rows(
            &mut tx,
            &format!(
                "SELECT {} FROM {} ORDER BY id",
                listed(&r.columns, ""),
                ident(&table)
            ),
        );
        let wanted = wanted.map_err(|e| e.to_string())?;
        let found = r.table.select_all().map_err(|e| format!("{e:?}"))?;
        whole.compare(&table, &found.rows, &wanted);
        ask(&mut tx, r, &wanted, &mut asked)?;
        for (column, to) in foreign(&mut tx, &table)? {
            if !r.columns.iter().any(|c| c.name == column) {
                // It is in the other part of the table.
                continue;
            }
            let Some(right) = lanes.residents.iter().find(|r| table_of(&r.model) == to) else {
                continue;
            };
            let found = r
                .table
                .left_join(&column, &right.table)
                .map_err(|e| format!("{e:?}"))?;
            let sql = format!(
                "SELECT {}, {} FROM {} l LEFT JOIN {} r ON r.id = l.{} ORDER BY l.id",
                listed(&r.columns, "l."),
                listed(&right.columns, "r."),
                ident(&table),
                ident(&to),
                ident(&column),
            );
            let wanted = rows(&mut tx, &sql).map_err(|e| e.to_string())?;
            joined.compare(&sql, &found.rows, &wanted);
        }
    }
    for r in &mut lanes.residents {
        let ids = rows(
            &mut tx,
            &format!("SELECT id FROM {} ORDER BY id", ident(&table_of(&r.model))),
        );
        let ids: Vec<u64> = ids
            .map_err(|e| e.to_string())?
            .iter()
            .filter_map(|row| row[0].as_ref()?.parse().ok())
            .collect();
        write_out(&mut tx, r, &ids, &mut written)?;
    }
    let mut good = true;
    for (what, t) in [
        ("tables", whole),
        ("questions", asked),
        ("joins", joined),
        ("written out", written),
    ] {
        println!(
            "{what}: {} with {} rows, {} differ",
            t.asked, t.kept, t.wrong
        );
        good &= t.wrong == 0;
    }
    Ok(good)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [url] = &*args else {
        eprintln!("usage: od-lanes <connection string>");
        return ExitCode::FAILURE;
    };
    match run(url) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
