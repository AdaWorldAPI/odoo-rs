//! Which rows a question keeps, without a database. The binary `od-lanes`
//! compares the same with PostgreSQL.

use od_lanes::{classid_of, Column, Op, Order, Refused, Resident, Test, Texts};

const CLASS: u32 = 0x020A_0002;

/// The rows have the ids 1 to 6.
fn resident() -> Resident {
    let columns = [
        ("id", "integer"),
        ("amount", "numeric"),
        ("day", "date"),
        ("name", "character varying"),
        ("open", "boolean"),
        ("level", "integer"),
        ("rate", "double precision"),
        ("label", "jsonb"),
        ("at", "timestamp without time zone"),
        ("since", "timestamp without time zone"),
    ];
    let column = |(name, ty): (&str, &str)| Column {
        name: name.to_owned(),
        ty: ty.to_owned(),
        order: Order::of(ty, Texts::Bytes),
    };
    #[rustfmt::skip]
    let rows = vec![
        vec![Some("1"), Some("10.00"), Some("2024-01-31"), Some("a"),  Some("t"), Some("-5"), Some("1e-05"), Some("{\"de\": \"x\"}"), Some("2024-01-31 10:00:00"), Some("2024-01-31 10:00:00")],
        vec![Some("2"), Some("9.5"),   Some("2024-02-01"), Some("b"),  Some("f"), Some("0"),  Some("0"),     Some("{\"de\": \"y\"}"), Some("2024-01-31 10:00:00.5"), Some("2024-01-31 10:00:01")],
        vec![Some("3"), Some("10"),    Some("1970-01-01"), Some(""),   Some("t"), Some("7"),  Some("0.5"),   None,                    Some("2024-01-31 10:00:01"), None],
        vec![Some("4"), None,          None,               None,       None,      None,       None,          None,                    None, None],
        vec![Some("5"), Some("-3.25"), Some("2025-12-31"), Some("ab"), Some("f"), Some("7"),  Some("-2"),    Some("{\"de\": \"x\"}"), None, None],
        vec![Some("6"), Some("0.00"),  Some("2024-02-29"), Some("B"),  Some("t"), Some("2147483647"), Some("12"), None,               None, None],
    ];
    Resident::place(
        "a.model",
        CLASS,
        columns.into_iter().map(column).collect(),
        &rows,
    )
    .expect("it is placed")
}

fn is(column: &str, op: Op, value: &str) -> Test {
    Test::Is(column.to_owned(), op, value.to_owned())
}

fn not(test: Test) -> Test {
    Test::Not(Box::new(test))
}

fn ids(test: &Test) -> Vec<usize> {
    let kept = resident().keep(test).expect("it has an answer");
    let at = |p: &usize| kept[p / 64] >> (p % 64) & 1 == 1;
    (0..64).filter(at).map(|p| p + 1).collect()
}

#[test]
fn numbers_compare_by_value_and_not_by_their_texts() {
    assert_eq!(ids(&is("amount", Op::Eq, "10.0")), [1, 3]);
    assert_eq!(ids(&is("amount", Op::Lt, "10")), [2, 5, 6]);
    assert_eq!(ids(&is("amount", Op::Ge, "9.5")), [1, 2, 3]);
    assert_eq!(ids(&is("amount", Op::Ne, "0")), [1, 2, 3, 5]);
    assert_eq!(ids(&is("rate", Op::Gt, "0.000001")), [1, 3, 6]);
}

#[test]
fn dates_have_an_order_in_an_unsigned_lane() {
    assert_eq!(ids(&is("day", Op::Lt, "2024-02-01")), [1, 3]);
    assert_eq!(ids(&is("day", Op::Le, "2024-02-01")), [1, 2, 3]);
    assert_eq!(ids(&is("day", Op::Gt, "2024-02-01")), [5, 6]);
    assert_eq!(ids(&is("day", Op::Ge, "2024-02-01")), [2, 5, 6]);
    // The first day that the lane has.
    assert_eq!(ids(&is("day", Op::Lt, "1970-01-01")), Vec::<usize>::new());
    assert_eq!(ids(&is("day", Op::Ge, "1970-01-01")), [1, 2, 3, 5, 6]);
    assert_eq!(ids(&is("day", Op::Eq, "1970-01-01")), [3]);
}

#[test]
fn a_part_of_a_second_is_kept() {
    assert_eq!(ids(&is("at", Op::Gt, "2024-01-31 10:00:00")), [2, 3]);
    assert_eq!(ids(&is("at", Op::Lt, "2024-01-31 10:00:01")), [1, 2]);
}

/// All of `since` are whole seconds, so it has a lane of them.
#[test]
fn a_part_of_a_second_is_between_two_whole_ones() {
    for (op, wanted) in [
        (Op::Lt, vec![1]),
        (Op::Le, vec![1]),
        (Op::Eq, vec![]),
        (Op::Ne, vec![1, 2]),
        (Op::Gt, vec![2]),
        (Op::Ge, vec![2]),
    ] {
        let of = |value| ids(&is("since", op, value));
        assert_eq!(of("2024-01-31 10:00:00.5"), wanted, "{op:?}");
        assert_eq!(
            of("2024-01-31 10:00:00.0"),
            of("2024-01-31 10:00:00"),
            "{op:?}"
        );
    }
}

#[test]
fn integers_out_of_the_lane_are_on_one_side_of_all_of_it() {
    assert_eq!(ids(&is("level", Op::Lt, "2147483648")), [1, 2, 3, 5, 6]);
    assert_eq!(ids(&is("level", Op::Gt, "-2147483649")), [1, 2, 3, 5, 6]);
    assert_eq!(ids(&is("level", Op::Ge, "2147483648")), Vec::<usize>::new());
    assert_eq!(
        ids(&not(is("level", Op::Eq, "2147483648"))),
        [1, 2, 3, 5, 6]
    );
    assert_eq!(ids(&is("level", Op::Le, "0")), [1, 2]);
}

#[test]
fn what_is_null_is_neither_true_nor_false() {
    assert_eq!(ids(&Test::Null("name".to_owned())), [4]);
    assert_eq!(ids(&not(Test::Null("name".to_owned()))), [1, 2, 3, 5, 6]);
    assert_eq!(ids(&is("name", Op::Eq, "")), [3]);
    assert_eq!(ids(&not(is("name", Op::Eq, "a"))), [2, 3, 5, 6]);
    assert_eq!(ids(&is("open", Op::Ne, "t")), [2, 5]);
    let either = Test::Any(vec![
        is("open", Op::Eq, "f"),
        Test::Null("label".to_owned()),
    ]);
    assert_eq!(ids(&either), [2, 3, 4, 5, 6]);
    assert_eq!(ids(&not(either)), [1]);
    // None of no values, but nothing is known of NULL.
    let none = Test::In("level".to_owned(), vec![]);
    assert_eq!(ids(&none), Vec::<usize>::new());
    assert_eq!(ids(&not(none)), [1, 2, 3, 5, 6]);
}

#[test]
fn a_value_that_no_row_has_is_equal_to_none() {
    assert_eq!(ids(&is("name", Op::Eq, "zz")), Vec::<usize>::new());
    assert_eq!(ids(&is("name", Op::Ne, "zz")), [1, 2, 3, 5, 6]);
    assert_eq!(ids(&is("name", Op::Lt, "aa")), [1, 3, 6]);
}

#[test]
fn texts_are_matched_and_looked_up() {
    assert_eq!(ids(&Test::Like("name".to_owned(), "a%".to_owned())), [1, 5]);
    let set = vec!["B".to_owned(), "b".to_owned(), "zz".to_owned()];
    assert_eq!(ids(&Test::In("name".to_owned(), set)), [2, 6]);
    assert_eq!(ids(&is("label", Op::Eq, "{\"de\": \"x\"}")), [1, 5]);
    assert_eq!(ids(&is("label", Op::Ne, "{\"de\": \"x\"}")), [2]);
}

#[test]
fn what_has_no_answer_is_refused() {
    let refused = |test: &Test| resident().keep(test).expect_err("it is refused");
    let no_value = |c: &str, v: &str| Refused::NoValue(c.to_owned(), v.to_owned());
    assert_eq!(
        refused(&is("label", Op::Lt, "{}")),
        Refused::NoOrder("label".to_owned())
    );
    assert_eq!(
        refused(&is("open", Op::Lt, "t")),
        Refused::NoOrder("open".to_owned())
    );
    assert_eq!(
        refused(&is("nothing", Op::Eq, "1")),
        Refused::NoColumn("nothing".to_owned())
    );
    for (column, value) in [
        ("amount", "ten"),
        ("day", "2024-02-30"),
        ("open", "yes"),
        ("level", "1.5"),
        ("since", "2024-01-31 10:00:00."),
        ("since", "2024-01-31 10:00:00.x"),
    ] {
        assert_eq!(refused(&is(column, Op::Eq, value)), no_value(column, value));
    }
}

#[test]
fn a_model_has_the_classid_that_odoos_port_gives_it() {
    assert_eq!(classid_of("account.move"), Some(0x0202_0002));
    assert_eq!(classid_of("account.analytic.line"), Some(0x0103_0002));
    assert_eq!(classid_of("res.users"), Some(0x0B0C_0002));
    assert_eq!(classid_of("mail.mail"), None);
}
