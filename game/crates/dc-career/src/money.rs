//! Money is whole cents, always (docs/padroes.md).

/// `R$ 1.250`, or `R$ 84,50` when there are cents.
pub fn reais(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let (whole, rest) = (cents.unsigned_abs() / 100, cents.unsigned_abs() % 100);
    let digits = whole.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    if rest == 0 {
        format!("{sign}R$ {grouped}")
    } else {
        format!("{sign}R$ {grouped},{rest:02}")
    }
}

/// Rounded to whole reais, for prices that come out of a sum.
pub(crate) fn round_to_real(cents: f64) -> i64 {
    (cents / 100.0).round() as i64 * 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_is_written_the_brazilian_way() {
        assert_eq!(reais(0), "R$ 0");
        assert_eq!(reais(35_000), "R$ 350");
        assert_eq!(reais(8_450), "R$ 84,50");
        assert_eq!(reais(123_456_705), "R$ 1.234.567,05");
        assert_eq!(reais(-120_000), "-R$ 1.200");
    }
}
