//! The payment reference of a posted customer invoice
//! (`_get_invoice_computed_reference`).

/// ISO 11649, `RF18 1234 5678 9`.
pub(crate) fn iso_11649(number: &str) -> String {
    let remainder = format!("{number}RF00").chars().fold(0_u32, |acc, c| {
        let digit = c.to_digit(36).unwrap_or(0);
        (acc * if digit < 10 { 10 } else { 100 } + digit) % 97
    });
    let groups: Vec<String> = number
        .chars()
        .collect::<Vec<_>>()
        .chunks(4)
        .map(|c| c.iter().collect())
        .collect();
    format!("RF{:02} {}", 98 - remainder, groups.join(" "))
}

/// The digits of a text.
pub(crate) fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn iso_11649_matches_the_example_in_odoo() {
        assert_eq!(super::iso_11649("123456789"), "RF18 1234 5678 9");
    }
}
