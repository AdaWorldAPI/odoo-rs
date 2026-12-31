//! Odoo's tables in resident lanes.
//!
//! PostgreSQL's rows go in as PostgreSQL prints them ([`Lanes::read`]), through
//! `lance_graph_intake::Table`: one lane per column, read in place through its
//! DT64 binding. What a column holds comes from PostgreSQL's catalog, never
//! from a table written here. A question ([`Test`]) becomes one Quack filter
//! over the lanes ([`Resident::keep`]), and a selection goes back out as `COPY`
//! text.
//!
//! # Which class
//!
//! A model stands under the classid that Odoo's port has for it
//! ([`classid_of`]): the shared concept on the left and Odoo's `0x0002` on the
//! right. Nothing is minted here. A model without one is not placed and is
//! listed ([`Slag::NoClass`]). One classid has one basis, so where the port
//! names two models alike (`product.template` and `product.product`) only the
//! first is placed and the other is listed ([`Slag::ClassTaken`]).
//!
//! `account.move` has two classids, a graph of fields each, and so stands in two
//! residents ([`graphs`]). Which column belongs to which says the codebook.

mod kept;
mod links;
mod near;
mod order;
mod question;
mod search;
mod view;

use std::collections::BTreeSet;
use std::fmt;

use lance_graph_contract::pg_row::PgType;
use lance_graph_intake::{ColumnConfig, IntakeRefusal, ShapeConfig, Table};
use ogar_vocab::class_ids::COMMERCIAL_DOCUMENT_EXT;
use ogar_vocab::ports::{OdooPort, PortSpec};
use postgres::{GenericClient, SimpleQueryMessage, Transaction};

pub use kept::{Keeps, Kept};
pub use near::{Counts, Hot, Tiers};
pub use order::{Order, Texts};
pub use question::{Op, Refused, Test};

/// So many fields a table of `lance_graph_intake` has: one tile. A class has room for four.
const TILE: usize = 64;

/// The classid under which the records of `model` stand, if Odoo's port has
/// one.
#[must_use]
pub fn classid_of(model: &str) -> Option<u32> {
    OdooPort::class_id(model).map(|on| u32::from(on) << 16 | u32::from(OdooPort::APP_PREFIX))
}

/// The codebook, which has the fields of a second graph in a group of its own.
const CODEBOOK: &str = include_str!("../../../data/codebook.tsv");

/// The columns of a table by the classid that each stands under. One that the
/// codebook does not have is with the last graph, where there is room.
fn graphs(model: &str, class: u32, columns: Vec<Column>) -> Vec<(u32, Vec<Column>)> {
    if model != "account.move" {
        return vec![(class, columns)];
    }
    let first: BTreeSet<&str> = CODEBOOK
        .lines()
        .filter_map(|line| line.strip_prefix("account_move.field\t"))
        .filter_map(|line| line.split_once("\todoo:account_move."))
        .map(|(_, name)| name)
        .collect();
    let second = u32::from(COMMERCIAL_DOCUMENT_EXT) << 16 | class & 0xFFFF;
    let is_id = |column: &Column| column.name == "id";
    let of = |own: bool| {
        let here = |c: &&Column| is_id(c) || first.contains(c.name.as_str()) == own;
        columns.iter().filter(here).cloned().collect()
    };
    vec![(class, of(true)), (second, of(false))]
}

/// The columns of a graph in tiles of one table each, all with the ids.
fn tiles((class, columns): (u32, Vec<Column>)) -> Vec<(u32, Vec<Column>)> {
    if columns.len() <= TILE {
        return vec![(class, columns)];
    }
    let (ids, others): (Vec<Column>, _) = columns.into_iter().partition(|c| c.name == "id");
    let of = |others: &[Column]| (class, [&ids, others].concat());
    others.chunks(TILE - 1).map(of).collect()
}

/// The models that Odoo's port has a classid for, in the port's order.
pub fn models() -> impl Iterator<Item = &'static str> {
    OdooPort::aliases().iter().map(|(model, _)| *model)
}

/// What is not in the lanes as it is in PostgreSQL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slag {
    /// Odoo's port has no classid for the model.
    NoClass { model: String },
    /// The model's classid already has the basis of another model.
    ClassTaken { model: String, by: String },
    /// The database has no such table.
    NoTable { model: String },
    /// A class has no room for this many columns.
    TooWide { model: String, columns: usize },
    /// The column's type has no lane of its own: its texts are held as codes.
    /// It compares by value all the same, over the codebook ([`Order`]).
    HeldAsText {
        model: String,
        column: String,
        ty: String,
    },
}

impl Slag {
    /// The model that this is about.
    #[must_use]
    pub fn model(&self) -> &str {
        match self {
            Self::NoClass { model }
            | Self::ClassTaken { model, .. }
            | Self::NoTable { model }
            | Self::TooWide { model, .. }
            | Self::HeldAsText { model, .. } => model,
        }
    }
}

/// One column: what PostgreSQL calls its type, and how its values compare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    pub ty: String,
    pub order: Order,
}

/// One table in its lanes, or the part of one that is a graph of its own, each
/// with the ids.
pub struct Resident {
    pub model: String,
    pub class: u32,
    pub table: Table,
    pub columns: Vec<Column>,
}

/// The tables of the models that were asked for.
#[derive(Default)]
pub struct Lanes {
    pub residents: Vec<Resident>,
    pub slag: Vec<Slag>,
}

/// Why nothing was placed.
#[derive(Debug)]
pub enum Error {
    Postgres(postgres::Error),
    Intake(String, IntakeRefusal),
    /// A table that joins two others, and why it is no relation of a cube.
    Cube(String, String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Postgres(e) => write!(f, "{e}"),
            Error::Intake(model, e) => write!(f, "{model}: {e:?}"),
            Error::Cube(table, e) => write!(f, "{table}: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<postgres::Error> for Error {
    fn from(e: postgres::Error) -> Self {
        Error::Postgres(e)
    }
}

/// The rows of a statement, as PostgreSQL prints them.
pub fn rows(
    client: &mut impl GenericClient,
    sql: &str,
) -> Result<Vec<Vec<Option<String>>>, postgres::Error> {
    let answer = client.simple_query(sql)?;
    let rows = answer.iter().filter_map(|message| match message {
        SimpleQueryMessage::Row(row) => Some(
            (0..row.len())
                .map(|k| row.get(k).map(str::to_owned))
                .collect(),
        ),
        _ => None,
    });
    Ok(rows.collect())
}

/// `name` as an identifier in SQL.
#[must_use]
pub fn ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// `text` as a literal in SQL.
#[must_use]
pub fn literal(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

impl Lanes {
    /// Places the tables of `models`, in this order.
    ///
    /// What the lanes hold is what the transaction sees. For the tables to agree
    /// with each other it has to be `REPEATABLE READ`, and whoever compares the
    /// lanes with the database has to ask in the same one. For the rest of it
    /// PostgreSQL prints times and floats as the lanes read them.
    pub fn read(tx: &mut Transaction<'_>, models: &[&str]) -> Result<Self, Error> {
        tx.batch_execute("SET LOCAL datestyle = 'ISO'; SET LOCAL extra_float_digits = 1")?;
        let mut lanes = Lanes::default();
        for &model in models {
            let Some(class) = classid_of(model) else {
                let model = model.to_owned();
                lanes.slag.push(Slag::NoClass { model });
                continue;
            };
            let columns = catalog(tx, &table_of(model))?;
            if columns.is_empty() {
                let model = model.to_owned();
                lanes.slag.push(Slag::NoTable { model });
                continue;
            }
            let same = |r: &&Resident| classid_of(&r.model) == Some(class);
            if let Some(by) = lanes.residents.iter().find(same) {
                let (model, by) = (model.to_owned(), by.model.clone());
                lanes.slag.push(Slag::ClassTaken { model, by });
                continue;
            }
            let all = graphs(model, class, columns);
            if let Some((_, wide)) = all.iter().find(|(_, c)| c.len() > 4 * (TILE - 1) + 1) {
                let (model, columns) = (model.to_owned(), wide.len());
                lanes.slag.push(Slag::TooWide { model, columns });
                continue;
            }
            let all = all.into_iter().flat_map(tiles).collect::<Vec<_>>();
            for (class, columns) in all {
                let sql = format!(
                    "SELECT {} FROM {} ORDER BY id",
                    listed(&columns, ""),
                    ident(&table_of(model))
                );
                let texts = rows(tx, &sql)?;
                let texts: Vec<Vec<Option<&str>>> = texts
                    .iter()
                    .map(|row| row.iter().map(Option::as_deref).collect())
                    .collect();
                let resident = Resident::place(model, class, columns, &texts)?;
                lanes.slag.extend(resident.held_as_text());
                lanes.residents.push(resident);
            }
        }
        Ok(lanes)
    }

    /// The table of `model`, if it is placed: a resident for each graph and tile.
    pub fn get<'a>(&'a self, model: &'a str) -> impl Iterator<Item = &'a Resident> {
        self.residents.iter().filter(move |r| r.model == model)
    }
}

/// Columns as SQL lists them, those of `alias.` with that before each.
#[must_use]
pub fn listed(columns: &[Column], alias: &str) -> String {
    let names = columns.iter().map(|c| format!("{alias}{}", ident(&c.name)));
    names.collect::<Vec<_>>().join(", ")
}

/// The table of a model that says nothing else, as all that are placed do.
#[must_use]
pub fn table_of(model: &str) -> String {
    model.replace('.', "_")
}

/// The columns of a table as PostgreSQL's catalog has them; none when there is
/// no such table.
fn catalog(client: &mut impl GenericClient, table: &str) -> Result<Vec<Column>, Error> {
    // A column has a collation of its own or that of the database, which can be
    // ICU's (from PostgreSQL 15 on, where the column that says so is).
    let sql = format!(
        "SELECT a.attname, format_type(a.atttypid, a.atttypmod), CASE \
                WHEN NOT COALESCE(l.collisdeterministic, true) THEN 'unknown' \
                WHEN l.collname = 'default' AND COALESCE(to_jsonb(d)->>'datlocprovider', 'c') = 'c' THEN d.datcollate \
                WHEN l.collname <> 'default' AND l.collprovider = 'c' THEN l.collcollate \
                ELSE 'other' END \
           FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid \
           JOIN pg_database d ON d.datname = current_database() \
           LEFT JOIN pg_collation l ON l.oid = a.attcollation \
          WHERE c.relkind = 'r' AND c.relnamespace = current_schema()::regnamespace \
            AND c.relname = {} AND a.attnum > 0 AND NOT a.attisdropped \
          ORDER BY a.attnum",
        literal(table),
    );
    let column = |row: Vec<Option<String>>| {
        let mut row = row.into_iter().flatten();
        let (name, ty, collation) = (row.next()?, row.next()?, row.next()?);
        let order = Order::of(&ty, Texts::of(&collation));
        Some(Column { name, ty, order })
    };
    Ok(rows(client, &sql)?.into_iter().filter_map(column).collect())
}

impl Column {
    /// Whether a value that a statement names as `ty` is one of the column's own type.
    fn is_of(&self, ty: &str) -> bool {
        let own = self.ty.split('(').next().unwrap_or(&self.ty).trim_end();
        let own = own.strip_suffix(" without time zone").unwrap_or(own);
        own == ty
    }
}

impl Resident {
    /// Places `rows`, which have one cell for each of `columns`, `id` among
    /// them.
    pub fn place(
        model: &str,
        class: u32,
        columns: Vec<Column>,
        rows: &[Vec<Option<&str>>],
    ) -> Result<Self, Error> {
        let mut config = ShapeConfig {
            key: Some("id".to_owned()),
            ..ShapeConfig::default()
        };
        for (k, column) in columns.iter().enumerate() {
            let ty = match PgType::parse(&column.ty) {
                // The lane holds whole seconds.
                Ok(PgType::Timestamp(_)) if rows.iter().any(|r| has_fraction(r[k])) => PgType::Text,
                Ok(ty) => ty,
                Err(_) => PgType::Text,
            };
            let ty = Some(ty);
            let given = ColumnConfig {
                ty,
                ..ColumnConfig::default()
            };
            config.columns.insert(column.name.clone(), given);
        }
        let names: Vec<&str> = columns.iter().map(|c| c.name.as_str()).collect();
        let table = Table::from_rows(&table_of(model), class, &names, rows, &config)
            .map_err(|e| Error::Intake(model.to_owned(), e))?;
        let model = model.to_owned();
        Ok(Resident {
            model,
            class,
            table,
            columns,
        })
    }

    /// The columns whose type has no lane of its own.
    fn held_as_text(&self) -> impl Iterator<Item = Slag> + '_ {
        let columns = self.columns.iter().zip(self.table.shape());
        let held = columns.filter(|(column, shape)| {
            shape.col.ty == PgType::Text && PgType::parse(&column.ty) != Ok(PgType::Text)
        });
        held.map(|(column, _)| Slag::HeldAsText {
            model: self.model.clone(),
            column: column.name.clone(),
            ty: column.ty.clone(),
        })
    }
}

fn has_fraction(cell: Option<&str>) -> bool {
    cell.is_some_and(|text| text.contains('.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_stands_in_two_graphs() {
        let column = |name: &str| Column {
            name: name.to_owned(),
            ty: "integer".to_owned(),
            order: Order::None,
        };
        let names = |columns: &[Column]| -> Vec<String> {
            columns.iter().map(|c| c.name.clone()).collect()
        };
        let given = ["id", "journal_id", "partner_id", "not_in_the_codebook"].map(column);
        let class = classid_of("account.move").unwrap();
        let of_a_move = graphs("account.move", class, given.to_vec());
        let [(first, own), (second, other)] = &*of_a_move else {
            panic!("{of_a_move:?}");
        };
        assert_eq!((*first, *second), (0x0202_0002, 0x020E_0002));
        assert_eq!(names(own), ["id", "journal_id"]);
        assert_eq!(names(other), ["id", "partner_id", "not_in_the_codebook"]);
        let wide: Vec<Column> = (0..65).map(|n| column(&format!("c{n}"))).collect();
        let wide = [&wide[..3], &[column("id")], &wide[3..]].concat();
        let of_a_company = tiles((9, wide));
        let widths: Vec<_> = of_a_company.iter().map(|(on, c)| (*on, c.len())).collect();
        assert_eq!(widths, [(9, 64), (9, 3)]);
        assert_eq!(names(&of_a_company[1].1), ["id", "c63", "c64"]);
        let of_a_line = graphs("account.move.line", 7, given.to_vec());
        assert_eq!(of_a_line, [(7, given.to_vec())]);
    }
}
