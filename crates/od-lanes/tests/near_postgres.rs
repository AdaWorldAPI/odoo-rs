//! What the lanes know of others who write. Needs a PostgreSQL in which
//! databases may be made: `OD_LANES_PG="host=... port=... user=..."`. Without it
//! nothing is tested, and the test says so.

use od_lanes::Hot;
use postgres::{Client, IsolationLevel, NoTls, Transaction};

fn session(client: &mut Client) -> Transaction<'_> {
    let one = client.build_transaction();
    let one = one.isolation_level(IsolationLevel::RepeatableRead);
    one.start().unwrap()
}

/// How many tables a session of its own reads, which does `sql`; `meanwhile` is
/// what somebody else does before it is over.
fn read(hot: &mut Hot, us: &mut Client, sql: &str, meanwhile: impl FnOnce()) -> u64 {
    let before = hot.counts.read;
    let mut tx = session(us);
    // Only what somebody asked for is read.
    hot.wants("account_tax");
    hot.begin(&mut tx).unwrap();
    for part in sql.split(';') {
        if part.trim_start().starts_with("RELEASE") {
            hot.ending(&mut tx).unwrap();
        }
        tx.batch_execute(part).unwrap();
    }
    meanwhile();
    hot.ending(&mut tx).unwrap();
    tx.commit().unwrap();
    let mut tx = us.transaction().unwrap();
    hot.committed(&mut tx).unwrap();
    hot.counts.read - before
}

#[test]
fn the_tables_are_read_again_when_somebody_else_wrote() {
    let Ok(url) = std::env::var("OD_LANES_PG") else {
        eprintln!("SKIP: OD_LANES_PG is not set");
        return;
    };
    let name = format!("od_lanes_test_{}", std::process::id());
    let mut server = Client::connect(&format!("{url} dbname=postgres"), NoTls).unwrap();
    server
        .batch_execute(&format!("CREATE DATABASE {name}"))
        .unwrap();
    let connect = || Client::connect(&format!("{url} dbname={name}"), NoTls).unwrap();
    let (mut us, mut they) = (connect(), connect());
    us.batch_execute("CREATE TABLE account_tax (id int PRIMARY KEY, name text); CREATE TABLE aside (id int); INSERT INTO account_tax VALUES (1, 'a')")
        .unwrap();
    let mut hot = Hot::new(false);
    let nothing = "SELECT 1";
    let ours = "UPDATE account_tax SET name = 'b'; SAVEPOINT s; UPDATE account_tax SET name = 'c'; RELEASE s;
                SAVEPOINT t; UPDATE account_tax SET name = 'd'; ROLLBACK TO t";
    let theirs = "INSERT INTO account_tax VALUES ((SELECT max(id) + 1 FROM account_tax), 'x')";
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 1);
    // What a session writes itself, in parts and with one that is taken back.
    assert_eq!(read(&mut hot, &mut us, ours, || ()), 0);
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 0);
    // Somebody else writes while a session writes: the next one reads again.
    let meanwhile = || they.batch_execute(theirs).unwrap();
    assert_eq!(read(&mut hot, &mut us, ours, meanwhile), 0);
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 1);
    // And between two sessions.
    they.batch_execute(theirs).unwrap();
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 1);
    // One that began before a session and ends after it: until then nothing is
    // different.
    let mut other = they.transaction().unwrap();
    other.batch_execute(theirs).unwrap();
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 0);
    assert_eq!(read(&mut hot, &mut us, ours, || ()), 0);
    other.commit().unwrap();
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 1);
    // One that ends while a session is open.
    let mut other = they.transaction().unwrap();
    other.batch_execute(theirs).unwrap();
    let meanwhile = || other.commit().unwrap();
    assert_eq!(read(&mut hot, &mut us, ours, meanwhile), 0);
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 1);
    // One that is taken back wrote nothing.
    let meanwhile = || {
        let mut other = they.transaction().unwrap();
        other.batch_execute(theirs).unwrap();
        other.rollback().unwrap();
    };
    assert_eq!(read(&mut hot, &mut us, nothing, meanwhile), 0);
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 0);
    // Somebody writes elsewhere, before a session writes or after it did.
    let aside = "INSERT INTO aside VALUES (1)";
    they.batch_execute(aside).unwrap();
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 0);
    let meanwhile = || they.batch_execute(aside).unwrap();
    assert_eq!(read(&mut hot, &mut us, ours, meanwhile), 0);
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 1);
    // Nothing that is there is new, and the table is different all the same.
    for theirs in [
        "DELETE FROM account_tax WHERE id = 1",
        "ALTER TABLE account_tax ADD COLUMN note text",
        "ALTER TABLE account_tax DROP COLUMN note",
        "UPDATE account_tax SET name = 'y' WHERE id = 2",
        "TRUNCATE account_tax",
    ] {
        they.batch_execute(theirs).unwrap();
        assert_eq!(read(&mut hot, &mut us, nothing, || ()), 1, "{theirs}");
        they.batch_execute(aside).unwrap();
        assert_eq!(read(&mut hot, &mut us, nothing, || ()), 0, "{theirs}");
    }
    // Written in a part of a transaction, which has a number that no snapshot names, while
    // the transaction is open, and seen when that is not any more.
    they.batch_execute("INSERT INTO account_tax VALUES (1, 'a')")
        .unwrap();
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 1);
    let mut other = they.transaction().unwrap();
    let mut part = other.transaction().unwrap();
    part.batch_execute("UPDATE account_tax SET name = 'z'")
        .unwrap();
    part.commit().unwrap();
    // Somebody else goes on meanwhile, so that its number is not the last one.
    let mut third = connect();
    third.batch_execute(aside).unwrap();
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 0);
    other.commit().unwrap();
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 1);
    // Another table has the name now, with as many rows, all of them old.
    third
        .batch_execute("CREATE TABLE other_tax (id int PRIMARY KEY, name text); INSERT INTO other_tax VALUES (1, 'q')")
        .unwrap();
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 0);
    third
        .batch_execute("ALTER TABLE account_tax RENAME TO old_tax; ALTER TABLE other_tax RENAME TO account_tax")
        .unwrap();
    assert_eq!(read(&mut hot, &mut us, nothing, || ()), 1);
    drop((us, they, third));
    server
        .batch_execute(&format!("DROP DATABASE {name}"))
        .unwrap();
}
