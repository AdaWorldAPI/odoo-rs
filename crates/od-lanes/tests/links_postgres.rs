//! The lists of a many2many and the rows of a wide table, asked of the lanes and, by the
//! lanes themselves, of PostgreSQL. Needs a PostgreSQL in which databases may be made, as
//! `near_postgres.rs` does.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use od_lanes::{Hot, Tiers};
use od_orm::database::{Cell, Database, Failure, Links, Near, Rows};
use postgres::{Client, IsolationLevel, NoTls, SimpleQueryMessage, Transaction};

struct Cold(RefCell<Transaction<'static>>);

impl Database for Cold {
    fn query(&self, sql: &str) -> Result<Rows, Failure> {
        let rows = self.0.borrow_mut().simple_query(sql);
        let rows = rows.map_err(|e| Failure {
            state: String::new(),
            message: format!("{e:?}: {sql}"),
        })?;
        let rows = rows.iter().filter_map(|message| match message {
            SimpleQueryMessage::Row(row) => {
                let json = row.get(0).and_then(|text| serde_json::from_str(text).ok());
                Some(vec![json.map_or(Cell::Null, Cell::Json)])
            }
            _ => None,
        });
        Ok(Rows {
            names: Vec::new(),
            rows: rows.collect(),
        })
    }
}

/// Taxes and lines, each line with every tax whose number shares a bit with it. Half of
/// the taxes have no sequence, and their names repeat.
const TABLES: &str = "
    CREATE TABLE account_tax (id int PRIMARY KEY, sequence int, name text COLLATE \"C\");
    INSERT INTO account_tax SELECT n, CASE WHEN n % 2 = 0 THEN n % 5 END, chr(65 + n % 3)
      FROM generate_series(1, 40) n;
    CREATE TABLE line_tax (line_id int, tax_id int REFERENCES account_tax ON DELETE CASCADE);
    INSERT INTO line_tax SELECT l, t FROM generate_series(1, 20) l, generate_series(1, 40) t
     WHERE l & t <> 0 ORDER BY t % 7, l;";

#[test]
fn a_list_is_the_one_that_postgresql_has() {
    let Ok(url) = std::env::var("OD_LANES_PG") else {
        eprintln!("SKIP: OD_LANES_PG is not set");
        return;
    };
    let name = format!("od_lanes_links_{}", std::process::id());
    let mut server = Client::connect(&format!("{url} dbname=postgres"), NoTls).unwrap();
    server
        .batch_execute(&format!("CREATE DATABASE {name}"))
        .unwrap();
    let us = Client::connect(&format!("{url} dbname={name}"), NoTls).unwrap();
    let us: &'static mut Client = Box::leak(Box::new(us));
    us.batch_execute(TABLES).unwrap();
    let wide: Vec<String> = (0..130).map(|n| format!("c{n} int DEFAULT {n}")).collect();
    let wide = wide.join(", ");
    let wide = format!(
        "CREATE TABLE res_company (id int, {wide}); INSERT INTO res_company VALUES (3), (5)"
    );
    us.batch_execute(&wide).unwrap();

    let hot = Arc::new(Mutex::new(Hot::new(true)));
    let of = |order| Links {
        relation: "line_tax",
        one: "line_id",
        other: "tax_id",
        to: "account_tax",
        order,
    };
    let orders: [&'static [(&str, bool)]; 5] = [
        &[],
        &[("sequence", false)],
        &[("sequence", true), ("name", false)],
        &[("name", true), ("sequence", false)],
        &[("name", false), ("id", true)],
    ];
    let mut tx = us.build_transaction();
    tx = tx.isolation_level(IsolationLevel::RepeatableRead);
    let mut tx = tx.start().unwrap();
    // Nobody asked for the tables yet.
    hot.lock().unwrap().begin(&mut tx).unwrap();
    let cold = Rc::new(Cold(RefCell::new(tx)));
    let tiers = Tiers::new(Arc::clone(&hot), cold.clone());
    let ids: Vec<i64> = (0..=21).rev().collect();
    let company = ["c129", "c0", "id", "c63", "c62"];
    for order in orders {
        assert_eq!(tiers.near_links(&of(order), &ids).unwrap(), None);
    }
    assert_eq!(
        tiers
            .near_rows("res_company", &[5], &company, &mut |_, _| ())
            .unwrap(),
        None
    );
    hot.lock().unwrap().wants("account_tax");
    hot.lock().unwrap().begin(&mut cold.0.borrow_mut()).unwrap();

    // Each answer was compared, or this would be an error.
    for order in orders {
        let lists = tiers
            .near_links(&of(order), &ids)
            .unwrap()
            .expect("it is there");
        assert_eq!((lists.len(), lists[0].len(), lists[21].len()), (22, 0, 0));
        assert!(lists[1].len() > 9, "{lists:?}");
        // From the other side, whose records are in no order of their own.
        let back = Links {
            one: "tax_id",
            other: "line_id",
            to: "(SELECT generate_series(1, 20) AS id)",
            ..of(&[])
        };
        let back = tiers.near_links(&back, &[7, 41]).unwrap().expect("too");
        assert_eq!((back[0].len(), back[1].len()), (18, 0));
    }
    let mut row = Vec::new();
    let mut read = |column: usize, cell: Near<'_>| row.push((column, cell.json().unwrap()));
    let there = tiers.near_rows("res_company", &[5, 4], &company, &mut read);
    assert_eq!(there.unwrap().expect("it is there"), [5]);
    let cells = [129, 0, 5, 63, 62].map(Into::into).into_iter().enumerate();
    assert_eq!(row, cells.collect::<Vec<_>>());
    assert_eq!(hot.lock().unwrap().counts.compared, 11);

    // A tax that goes takes its pairs with it.
    tiers.query("DELETE FROM account_tax WHERE id = 1").unwrap();
    assert_eq!(tiers.near_links(&of(&[]), &ids).unwrap(), None);
    drop((tiers, cold));
    server
        .batch_execute(&format!("DROP DATABASE {name} WITH (FORCE)"))
        .unwrap();
}
