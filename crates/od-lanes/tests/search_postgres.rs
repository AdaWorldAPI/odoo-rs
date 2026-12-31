//! Searches in Odoo's form, asked of the lanes and of PostgreSQL. Needs a PostgreSQL in
//! which databases may be made, as `near_postgres.rs` does.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use od_lanes::{Hot, Tiers};
use od_orm::database::{Cell, Database, Failure, Rows};
use postgres::{Client, IsolationLevel, NoTls, Transaction};

struct Cold(RefCell<Transaction<'static>>);

impl Database for Cold {
    fn query(&self, sql: &str) -> Result<Rows, Failure> {
        let rows = self.0.borrow_mut().query(sql, &[]).map_err(|e| Failure {
            state: String::new(),
            message: format!("{e:?}: {sql}"),
        })?;
        let rows = rows
            .iter()
            .map(|row| vec![Cell::Int(row.get::<_, i32>(0).into())]);
        Ok(Rows {
            names: vec!["id".to_owned()],
            rows: rows.collect(),
        })
    }
}

/// The same numbers each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((self.0 >> 33) % sides as u64).unwrap()
    }

    fn of<'a>(&mut self, all: &[&'a str]) -> &'a str {
        all[self.roll(all.len())]
    }
}

const COLUMNS: [(&str, &[&str]); 7] = [
    ("company_id", &["1", "2", "3", "-4", "2147483648"]),
    ("state", &["'draft'", "'posted'", "'it''s'", "''"]),
    ("name", &["'a'", "'B'", "'/'"]),
    (
        "day",
        &[
            "'2024-01-31'::date",
            "'1969-07-20'::date",
            "'2030-01-01'::date",
        ],
    ),
    ("amount", &["0", "1.50", "-3", "1000000.01"]),
    (
        "moment",
        &[
            "'2024-01-31 10:00:00'::timestamp",
            "'2024-01-31 10:00:00.5'::timestamp",
            "'2024-01-31 10:00:00.0'::timestamp",
            "'2024-01-31 10:00:00.50'::timestamp",
        ],
    ),
    ("active", &["TRUE", "FALSE"]),
];

fn condition(dice: &mut Dice, depth: usize) -> String {
    if depth > 0 && dice.roll(3) > 0 {
        let by = dice.of(&[" AND ", " OR "]);
        let parts = (0..=dice.roll(3)).map(|_| condition(dice, depth - 1));
        let all = parts.collect::<Vec<_>>().join(by);
        return match dice.roll(5) {
            0 => format!("NOT ({all})"),
            _ => format!("({all})"),
        };
    }
    let (name, values) = COLUMNS[dice.roll(COLUMNS.len())];
    let column = format!("\"account_tax\".\"{name}\"");
    match dice.roll(8) {
        0 => format!("{column} IS NULL"),
        1 => format!("{column} IS NOT NULL"),
        2 => "\"account_tax\".\"active\" IS TRUE".to_owned(),
        3 => "\"account_tax\".\"active\" IS NOT TRUE".to_owned(),
        4 => dice.of(&["TRUE", "FALSE"]).to_owned(),
        5 if !["state", "name", "active"].contains(&name) => {
            let op = dice.of(&["<", "<=", ">", ">=", "=", "<>"]);
            format!("{column} {op} {}", dice.of(values))
        }
        _ => {
            let list: Vec<&str> = (0..=dice.roll(3)).map(|_| dice.of(values)).collect();
            let not = dice.of(&["", "NOT "]);
            format!("{column} {not}IN ({})", list.join(", "))
        }
    }
}

#[test]
fn the_lanes_find_what_postgresql_finds() {
    let Ok(url) = std::env::var("OD_LANES_PG") else {
        eprintln!("SKIP: OD_LANES_PG is not set");
        return;
    };
    let name = format!("od_lanes_search_{}", std::process::id());
    let mut server = Client::connect(&format!("{url} dbname=postgres"), NoTls).unwrap();
    let made = format!("CREATE DATABASE {name}");
    server.batch_execute(&made).unwrap();
    // It is there as long as what borrows it, which nothing takes back.
    let client = Client::connect(&format!("{url} dbname={name}"), NoTls).unwrap();
    let client: &'static mut Client = Box::leak(Box::new(client));
    client
        .batch_execute(
            "CREATE TABLE account_tax (id int PRIMARY KEY, company_id int, state varchar, name varchar COLLATE \"en-US-x-icu\",
                    day date, amount numeric, moment timestamp, active boolean);
             SELECT setseed(0.5);
             INSERT INTO account_tax SELECT i * 3,
                    (ARRAY[1, 2, 3, -4, NULL])[1 + floor(random() * 5)],
                    (ARRAY['draft', 'posted', 'it''s', '', NULL])[1 + floor(random() * 5)],
                    (ARRAY['a', 'B', '/', NULL])[1 + floor(random() * 4)],
                    CASE WHEN random() < 0.8 THEN DATE '2024-01-31' + floor(random() * 5)::int - 2 END,
                    (ARRAY[0, 1.5, 1.50, -3, 1000000.01, NULL])[1 + floor(random() * 6)],
                    CASE WHEN random() < 0.8 THEN TIMESTAMP '2024-01-31 10:00:00' + floor(random() * 5) * INTERVAL '0.5 s' END,
                    (ARRAY[true, false, NULL])[1 + floor(random() * 3)]
               FROM generate_series(1, 3000) i",
        )
        .unwrap();
    let hot = Arc::new(Mutex::new(Hot::new(true)));
    let mut tx = client
        .build_transaction()
        .isolation_level(IsolationLevel::RepeatableRead)
        .start()
        .unwrap();
    hot.lock().unwrap().wants("account_tax");
    hot.lock().unwrap().begin(&mut tx).unwrap();
    assert_eq!(hot.lock().unwrap().counts.read, 1);
    let tiers = Tiers::new(Arc::clone(&hot), Rc::new(Cold(RefCell::new(tx))));
    let ask = |sql: &str| {
        let found = tiers.query(sql).unwrap_or_else(|e| panic!("{e}\n{sql}"));
        found.rows.len()
    };
    let mut dice = Dice(7);
    let (mut some, all) = (0, 3000);
    for _ in 0..all {
        let mut sql = format!(
            "SELECT \"account_tax\".\"id\" FROM \"account_tax\" WHERE {}",
            condition(&mut dice, 3)
        );
        let mut by = Vec::new();
        for (column, _) in COLUMNS {
            if column != "name" && dice.roll(5) == 0 {
                let how = dice.of(&["", " ASC", " DESC", " ASC NULLS FIRST", " DESC NULLS LAST"]);
                by.push(format!("\"account_tax\".\"{column}\"{how}"));
            }
        }
        // Without the id two rows may be alike, and nobody has to say which is first.
        if by.is_empty() || dice.roll(4) > 0 {
            let how = dice.of(&["", " DESC"]);
            by.push(format!("\"account_tax\".\"id\"{how}"));
        }
        sql.push_str(" ORDER BY ");
        sql.push_str(&by.join(" , "));
        if dice.roll(3) == 0 {
            sql.push_str(&format!(" LIMIT {} OFFSET {}", dice.roll(9), dice.roll(4)));
        }
        some += usize::from(ask(&sql) > 0);
    }
    let counts = hot.lock().unwrap().counts;
    // The others leave the order open, or have a time that is not written as it is printed.
    assert!(counts.searched * 10 > all * 6, "{counts:?}");
    assert_eq!(
        (counts.searched, counts.compared),
        (counts.near, counts.near)
    );
    assert!(some * 2 > all as usize && some < all as usize, "{some}");
    // What leaves the order open is PostgreSQL's to say, and so is a text's.
    let from = "SELECT \"account_tax\".\"id\" FROM \"account_tax\"";
    for sql in [
        format!("{from} ORDER BY \"account_tax\".\"day\""),
        format!("{from} ORDER BY \"account_tax\".\"name\" , \"account_tax\".\"id\""),
        format!("{from} WHERE \"account_tax\".\"moment\" > '2024-01-31'::date ORDER BY \"account_tax\".\"id\""),
        from.to_owned(),
    ] {
        ask(&sql);
    }
    assert_eq!(hot.lock().unwrap().counts.searched, counts.searched);
    // One row needs no order.
    ask(&format!(
        "{from} WHERE \"account_tax\".\"id\" = 3 ORDER BY \"account_tax\".\"name\""
    ));
    assert_eq!(hot.lock().unwrap().counts.searched, counts.searched + 1);
    drop(tiers);
    let dropped = format!("DROP DATABASE {name} WITH (FORCE)");
    server.batch_execute(&dropped).unwrap();
}
