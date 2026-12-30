//! A search as Odoo writes it, read for the lanes.
//!
//! Odoo's compiled code makes the condition, that of an access rule too, and says it in
//! SQL (`Domain._to_sql`). So nothing of what Odoo means is said here a second time: a
//! statement is read as SQL is, and becomes a [`Test`], which has SQL's three values.
//! It is one table and these forms, which are nearly all that Odoo asks of one:
//!
//! ```text
//! SELECT "t"."id" FROM "t" WHERE ... ORDER BY "t"."a" DESC , "t"."id" LIMIT 1 OFFSET 2
//! "t"."a" IN (1, 2)    NOT IN    IS NULL    IS NOT NULL    IS TRUE    < '2024-01-31'::date
//! ( ... AND ... OR ... )    NOT ( ... )    TRUE    FALSE
//! ```
//!
//! Any other statement is none, and PostgreSQL has it.

use crate::{Op, Test};

/// A column that the rows are in the order of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct By {
    pub column: String,
    pub descends: bool,
    pub nulls_first: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Search {
    pub table: String,
    pub test: Test,
    pub by: Vec<By>,
    pub limit: Option<usize>,
    pub offset: usize,
    /// The columns that are compared with a value of a type that the statement names.
    pub typed: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
enum Token<'a> {
    /// In double quotes.
    Name(&'a str),
    Word(&'a str),
    Number(&'a str),
    Text(String),
    Sign(&'a str),
}

fn tokens(sql: &str) -> Option<Vec<Token<'_>>> {
    let (mut all, mut rest) = (Vec::new(), sql.trim_start());
    while let Some(c) = rest.chars().next() {
        let while_so = |is: fn(char) -> bool| rest.find(|c| !is(c)).unwrap_or(rest.len());
        let (token, len) = match c {
            '"' => {
                let end = rest[1..].find('"')?;
                (Token::Name(&rest[1..=end]), end + 2)
            }
            '\'' => {
                let (mut text, mut at) = (String::new(), 1);
                loop {
                    let end = at + rest[at..].find('\'')?;
                    text.push_str(&rest[at..end]);
                    at = end + 1;
                    if !rest[at..].starts_with('\'') {
                        break;
                    }
                    text.push('\'');
                    at += 1;
                }
                // It says something else where such texts have escapes.
                if text.contains('\\') {
                    return None;
                }
                (Token::Text(text), at)
            }
            '0'..='9' => {
                let len = while_so(|c| c.is_ascii_alphanumeric() || c == '.');
                (Token::Number(&rest[..len]), len)
            }
            '-' if rest[1..].starts_with(|c: char| c.is_ascii_digit()) => {
                let end = rest[1..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '.'));
                let len = end.map_or(rest.len(), |end| end + 1);
                (Token::Number(&rest[..len]), len)
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let len = while_so(|c| c.is_ascii_alphanumeric() || c == '_');
                // `E'...'` and others like it.
                if rest[len..].starts_with('\'') {
                    return None;
                }
                (Token::Word(&rest[..len]), len)
            }
            _ => {
                let signs = [
                    "::", "<=", ">=", "<>", "!=", "<", ">", "=", "(", ")", ",", ".",
                ];
                let sign = signs.into_iter().find(|sign| rest.starts_with(sign))?;
                (Token::Sign(&rest[..sign.len()]), sign.len())
            }
        };
        all.push(token);
        rest = rest[len..].trim_start();
    }
    Some(all)
}

struct Reader<'a> {
    tokens: Vec<Token<'a>>,
    at: usize,
    table: &'a str,
    typed: Vec<(String, String)>,
}

impl<'a> Reader<'a> {
    fn sign(&mut self, sign: &str) -> bool {
        let is = matches!(self.tokens.get(self.at), Some(Token::Sign(s)) if *s == sign);
        self.at += usize::from(is);
        is
    }

    /// Whether these words are next, which are passed then.
    fn words(&mut self, words: &str) -> bool {
        let words = words.split(' ');
        let next = self.tokens.get(self.at..).unwrap_or_default();
        let mut count = 0;
        for word in words {
            match next.get(count) {
                Some(Token::Word(w)) if w.eq_ignore_ascii_case(word) => count += 1,
                _ => return false,
            }
        }
        self.at += count;
        true
    }

    fn name(&mut self) -> Option<&'a str> {
        let Some(Token::Name(name)) = self.tokens.get(self.at) else {
            return None;
        };
        self.at += 1;
        Some(name)
    }

    /// `"t"."column"`, of the one table.
    fn column(&mut self) -> Option<String> {
        let of = self.name()?;
        let here = of == self.table && self.sign(".");
        here.then(|| self.name())?.map(str::to_owned)
    }

    fn whole(&mut self) -> Option<usize> {
        let Some(Token::Number(n)) = self.tokens.get(self.at) else {
            return None;
        };
        self.at += 1;
        n.parse().ok()
    }

    /// A value, spelled as PostgreSQL prints it, and the type that is named with it.
    fn value(&mut self) -> Option<(String, Option<String>)> {
        if self.words("TRUE") {
            return Some(("t".to_owned(), Some("boolean".to_owned())));
        }
        if self.words("FALSE") {
            return Some(("f".to_owned(), Some("boolean".to_owned())));
        }
        let value = match self.tokens.get(self.at)? {
            Token::Number(n) => (*n).to_owned(),
            Token::Text(text) => text.clone(),
            _ => return None,
        };
        self.at += 1;
        if !self.sign("::") {
            return Some((value, None));
        }
        let Some(Token::Word(ty)) = self.tokens.get(self.at) else {
            return None;
        };
        self.at += 1;
        Some((value, Some(ty.to_ascii_lowercase())))
    }

    fn compared(&mut self, column: &str) -> Option<String> {
        let (value, ty) = self.value()?;
        if let Some(ty) = ty {
            self.typed.push((column.to_owned(), ty));
        }
        Some(value)
    }

    fn any(&mut self) -> Option<Test> {
        let mut tests = vec![self.all()?];
        while self.words("OR") {
            tests.push(self.all()?);
        }
        Some(match tests.len() {
            1 => tests.remove(0),
            _ => Test::Any(tests),
        })
    }

    fn all(&mut self) -> Option<Test> {
        let mut tests = vec![self.one()?];
        while self.words("AND") {
            tests.push(self.one()?);
        }
        Some(match tests.len() {
            1 => tests.remove(0),
            _ => Test::All(tests),
        })
    }

    fn one(&mut self) -> Option<Test> {
        if self.words("NOT") {
            return Some(Test::Not(Box::new(self.one()?)));
        }
        if self.words("TRUE") {
            return Some(Test::All(Vec::new()));
        }
        if self.words("FALSE") {
            return Some(Test::Any(Vec::new()));
        }
        if self.sign("(") {
            let test = self.any()?;
            return self.sign(")").then_some(test);
        }
        let column = self.column()?;
        if self.words("IS") {
            let not = self.words("NOT");
            let test = if self.words("NULL") {
                Test::Null(column)
            } else if self.words("TRUE") {
                // It is never NULL itself.
                self.typed.push((column.clone(), "boolean".to_owned()));
                Test::All(vec![
                    Test::Not(Box::new(Test::Null(column.clone()))),
                    Test::Is(column, Op::Eq, "t".to_owned()),
                ])
            } else {
                return None;
            };
            return Some(match not {
                true => Test::Not(Box::new(test)),
                false => test,
            });
        }
        let not = self.words("NOT");
        if self.words("IN") {
            let mut values = Vec::new();
            if !self.sign("(") {
                return None;
            }
            loop {
                values.push(self.compared(&column)?);
                // Python has a tuple of one with a comma, and SQL has not.
                if !self.sign(",") {
                    break;
                }
            }
            if !self.sign(")") {
                return None;
            }
            let test = Test::In(column, values);
            return Some(match not {
                true => Test::Not(Box::new(test)),
                false => test,
            });
        }
        if not {
            return None;
        }
        let ops = [
            ("=", Op::Eq),
            ("<>", Op::Ne),
            ("!=", Op::Ne),
            ("<=", Op::Le),
            (">=", Op::Ge),
            ("<", Op::Lt),
            (">", Op::Gt),
        ];
        let (_, op) = ops.into_iter().find(|(sign, _)| self.sign(sign))?;
        let value = self.compared(&column)?;
        Some(Test::Is(column, op, value))
    }

    fn by(&mut self) -> Option<By> {
        let column = self.column()?;
        let descends = !self.words("ASC") && self.words("DESC");
        let nulls_first = if self.words("NULLS FIRST") {
            true
        } else if self.words("NULLS LAST") {
            false
        } else {
            descends
        };
        Some(By {
            column,
            descends,
            nulls_first,
        })
    }
}

/// The search that a statement is, if it is one of those here.
pub(crate) fn read(sql: &str) -> Option<Search> {
    // Most statements are none, and that is seen at once.
    let table = sql.strip_prefix("SELECT \"")?.split_once('"')?.0;
    let tokens = tokens(sql)?;
    let mut reader = Reader {
        tokens,
        at: 1,
        table,
        typed: Vec::new(),
    };
    if reader.column()? != "id" || !reader.words("FROM") || reader.name()? != table {
        return None;
    }
    let test = match reader.words("WHERE") {
        true => reader.any()?,
        false => Test::All(Vec::new()),
    };
    let mut by = Vec::new();
    if reader.words("ORDER BY") {
        by.push(reader.by()?);
        while reader.sign(",") {
            by.push(reader.by()?);
        }
    }
    let limit = match reader.words("LIMIT") {
        true => Some(reader.whole()?),
        false => None,
    };
    let offset = match reader.words("OFFSET") {
        true => reader.whole()?,
        false => 0,
    };
    (reader.at == reader.tokens.len()).then(|| Search {
        table: table.to_owned(),
        test,
        by,
        limit,
        offset,
        typed: reader.typed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is(column: &str, op: Op, value: &str) -> Test {
        Test::Is(column.to_owned(), op, value.to_owned())
    }

    fn within(column: &str, values: &[&str]) -> Test {
        let values = values.iter().map(|v| (*v).to_owned()).collect();
        Test::In(column.to_owned(), values)
    }

    fn null(column: &str) -> Test {
        Test::Null(column.to_owned())
    }

    fn not(test: Test) -> Test {
        Test::Not(Box::new(test))
    }

    fn by(column: &str, descends: bool, nulls_first: bool) -> By {
        By {
            column: column.to_owned(),
            descends,
            nulls_first,
        }
    }

    #[test]
    fn a_search_that_odoo_wrote() {
        let found = read(
            r#"SELECT "t"."id" FROM "t" WHERE ("t"."active" IS TRUE AND "t"."type" IN ('sale', 'it''s') AND ("t"."user_id" IN (-7) OR "t"."user_id" IS NULL) AND "t"."date" <= '2024-01-31'::date) AND "t"."company_id" NOT IN (1, 2) ORDER BY "t"."date" DESC , "t"."name" ASC NULLS FIRST, "t"."id"  LIMIT 1 OFFSET 3"#,
        );
        let active = Test::All(vec![not(null("active")), is("active", Op::Eq, "t")]);
        let user = Test::Any(vec![within("user_id", &["-7"]), null("user_id")]);
        let inner = Test::All(vec![
            active,
            within("type", &["sale", "it's"]),
            user,
            is("date", Op::Le, "2024-01-31"),
        ]);
        let named = |column: &str, ty: &str| (column.to_owned(), ty.to_owned());
        let wanted = Search {
            table: "t".to_owned(),
            test: Test::All(vec![inner, not(within("company_id", &["1", "2"]))]),
            by: vec![
                by("date", true, true),
                by("name", false, true),
                by("id", false, false),
            ],
            limit: Some(1),
            offset: 3,
            typed: vec![named("active", "boolean"), named("date", "date")],
        };
        assert_eq!(found, Some(wanted));
    }

    #[test]
    fn and_is_before_or() {
        let test = |w: &str| read(&format!("SELECT \"t\".\"id\" FROM \"t\" WHERE {w}")).unwrap();
        let (a, b, c) = (null("a"), null("b"), null("c"));
        let found = test(r#""t"."a" IS NULL OR "t"."b" IS NULL AND NOT "t"."c" IS NULL"#);
        let both = Test::All(vec![b.clone(), not(c)]);
        assert_eq!(found.test, Test::Any(vec![a.clone(), both]));
        let found = test(r#"("t"."a" IS NULL OR FALSE) AND TRUE AND "t"."b" IS NOT NULL"#);
        let either = Test::Any(vec![a, Test::Any(Vec::new())]);
        let all = vec![either, Test::All(Vec::new()), not(b)];
        assert_eq!(found.test, Test::All(all));
    }

    #[test]
    fn what_is_not_understood_is_no_search() {
        for rest in [
            r#", "u" WHERE "t"."a" = 1"#,
            r#" JOIN "u" ON TRUE"#,
            r#" WHERE "u"."a" = 1"#,
            r#" WHERE "t"."a" IN (SELECT 1)"#,
            r#" WHERE "t"."a" IN ()"#,
            r#" WHERE "t"."a" IN (1,)"#,
            r#" WHERE "t"."a" IN (NULL)"#,
            r#" WHERE "t"."a" = "t"."b""#,
            r#" WHERE "t"."a" ILIKE '%x%'"#,
            r#" WHERE "t"."a" ->> 'en_US' = 'x'"#,
            r#" WHERE "t"."a" = E'x'"#,
            r#" WHERE "t"."a" = 'x\'"#,
            r#" WHERE "t"."a" = 'x"#,
            r#" WHERE "t"."a" = 1 + 1"#,
            r#" WHERE ("t"."a" = 1"#,
            r#" WHERE "t"."a" = 1 -- x"#,
            r#" WHERE "t"."a" IS NOT DISTINCT FROM 1"#,
            r#" ORDER BY COALESCE("t"."a", FALSE)"#,
            r#" ORDER BY "t"."a" COLLATE "C""#,
            r#" LIMIT ALL"#,
            r#" FOR UPDATE"#,
            r#" ; DELETE FROM "t""#,
        ] {
            let sql = format!("SELECT \"t\".\"id\" FROM \"t\"{rest}");
            assert_eq!(read(&sql), None, "{sql}");
        }
        assert_eq!(read(r#"SELECT "t"."name" FROM "t""#), None);
        assert_eq!(read(r#"SELECT "t"."id" FROM "u" AS "t""#), None);
        assert!(read(r#"SELECT "t"."id" FROM "t""#).is_some());
    }
}
