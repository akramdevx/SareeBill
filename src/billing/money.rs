//! Money is stored as integer minor units. Every rate (tax, discount percentage) is a
//! basis-point style integer too, so `500` means `5.00%`.

/// The built-in fallback currencies before querying the `currencies` table.
pub const CURRENCIES: [&str; 18] = [
    "YER", "SAR", "USD", "EUR", "GBP", "AED", "EGP", "JOD", "KWD", "BHD", "OMR", "JPY", "CAD", "AUD", "MAD", "QAR",
    "IQD", "TND",
];

/// The largest amount a rounding step may produce, matching InvoiceKit's limit.
pub const LIMIT: i64 = 999_999_999_999_999;

/// Digits a price may have before the decimal point.
const WHOLE_DIGITS: usize = 12;

pub fn precision(currency: &str) -> u32 {
    match currency {
        "YER" | "JPY" => 0,
        "JOD" | "KWD" | "BHD" | "OMR" | "IQD" | "TND" => 3,
        _ => 2,
    }
}

/// Parses a non-negative decimal such as `"12.5"` into minor units, or `None` when it has more
/// digits or decimal places than `precision` allows.
pub fn parse(value: &str, precision: u32) -> Option<i64> {
    let (whole, fraction) = match value.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (value, None),
    };
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());

    let fraction = match fraction {
        Some(fraction) if precision == 0 || fraction.len() > precision as usize || !digits(fraction) => return None,
        Some(fraction) => Some(fraction),
        None => None,
    };
    if whole.len() > WHOLE_DIGITS || !digits(whole) {
        return None;
    }

    let minor = whole.parse::<i64>().ok()?.checked_mul(10_i64.pow(precision))?;
    let fraction = match fraction {
        Some(fraction) => fraction.parse::<i64>().ok()? * 10_i64.pow(precision - fraction.len() as u32),
        None => 0,
    };

    minor.checked_add(fraction)
}

/// Writes minor units as a decimal string such as `"-12.50"`, without grouping.
pub fn decimal(minor: i64, precision: u32) -> String {
    let digits = format!("{:01$}", minor.unsigned_abs(), precision as usize + 1);

    if precision == 0 {
        return format!("{}{digits}", sign(minor));
    }

    let split = digits.len() - precision as usize;
    format!("{}{}.{}", sign(minor), &digits[..split], &digits[split..])
}

/// Writes a decimal without trailing zeros, for quantities and rates: `"2.500"` becomes `"2"`.
pub fn trim(minor: i64, precision: u32) -> String {
    let decimal = decimal(minor, precision);
    decimal.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Formats minor units for people: `"12.50 USD"` or `"USD 12.50"`, grouped with commas.
pub fn format(minor: i64, currency: &str, position: &str, grouped: bool) -> String {
    format_with_precision(minor, currency, precision(currency), position, grouped)
}

/// Formats minor units using an explicit decimal precision (from the `currencies` table or invoice snapshot).
pub fn format_with_precision(minor: i64, currency: &str, decimals: u32, position: &str, grouped: bool) -> String {
    let mut amount = decimal(minor, decimals);

    if grouped {
        let (whole, fraction) = amount.split_once('.').unwrap_or((&amount, ""));
        let bytes = whole.as_bytes();
        let mut grouped = String::with_capacity(amount.len() + amount.len() / 3);

        for (index, byte) in bytes.iter().enumerate() {
            if index > 0 && byte.is_ascii_digit() && (bytes.len() - index) % 3 == 0 && bytes[index - 1].is_ascii_digit()
            {
                grouped.push(',');
            }
            grouped.push(*byte as char);
        }

        amount = match fraction {
            "" => grouped,
            fraction => format!("{grouped}.{fraction}"),
        };
    }

    if position == "before" {
        format!("{currency} {amount}")
    } else {
        format!("{amount} {currency}")
    }
}

/// Rounds `amount * factor / scale` half away from zero, or `None` when the result is too large.
pub fn rounded(amount: i64, factor: i64, scale: i64) -> Option<i64> {
    let result = (i128::from(amount) * i128::from(factor) + i128::from(scale / 2)) / i128::from(scale);

    i64::try_from(result).ok().filter(|result| *result <= LIMIT)
}

/// Converts minor units from one currency precision to another using `rate`
/// (where `1` unit of source currency equals `rate` units of target currency).
pub fn convert_minor(amount_minor: i64, from_precision: u32, to_precision: u32, rate: f64) -> Option<i64> {
    if !rate.is_finite() || rate <= 0.0 {
        return None;
    }
    let from_factor = 10_f64.powi(from_precision as i32);
    let to_factor = 10_f64.powi(to_precision as i32);
    let converted = ((amount_minor as f64) / from_factor * rate * to_factor).round();
    if !converted.is_finite() || converted.abs() > LIMIT as f64 {
        return None;
    }
    Some(converted as i64)
}

fn sign(minor: i64) -> &'static str {
    if minor < 0 { "-" } else { "" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precision_follows_the_currency() {
        assert_eq!(precision("JPY"), 0);
        assert_eq!(precision("KWD"), 3);
        assert_eq!(precision("USD"), 2);
    }

    #[test]
    fn parsing_accepts_at_most_the_precision_s_digits() {
        assert_eq!(parse("12", 2), Some(1200));
        assert_eq!(parse("12.5", 2), Some(1250));
        assert_eq!(parse("12.50", 2), Some(1250));
        assert_eq!(parse("0.01", 2), Some(1));
        assert_eq!(parse("1.234", 3), Some(1234));
        assert_eq!(parse("999999999999", 0), Some(999_999_999_999));

        assert_eq!(parse("12.500", 2), None);
        assert_eq!(parse("12.", 2), None);
        assert_eq!(parse(".5", 2), None);
        assert_eq!(parse("-1", 2), None);
        assert_eq!(parse("+1", 2), None);
        assert_eq!(parse("1 000", 2), None);
        assert_eq!(parse("١٢", 2), None);
        assert_eq!(parse("", 2), None);
        assert_eq!(parse("1.0", 0), None);
        assert_eq!(parse("1234567890123", 2), None);
    }

    #[test]
    fn decimals_round_trip() {
        assert_eq!(decimal(1250, 2), "12.50");
        assert_eq!(decimal(-1250, 2), "-12.50");
        assert_eq!(decimal(5, 3), "0.005");
        assert_eq!(decimal(1234, 0), "1234");
        assert_eq!(trim(2500, 3), "2.5");
        assert_eq!(trim(500, 2), "5");
        assert_eq!(trim(0, 3), "0");
    }

    #[test]
    fn formatting_groups_thousands_and_places_the_currency() {
        assert_eq!(format(12_345_670, "USD", "after", true), "123,456.70 USD");
        assert_eq!(format(12_345_670, "USD", "before", true), "USD 123,456.70");
        assert_eq!(format(12_345_670, "USD", "before", false), "USD 123456.70");
        assert_eq!(format(150, "JPY", "after", true), "150 JPY");
    }

    #[test]
    fn rounding_is_half_up_and_bounded() {
        assert_eq!(rounded(1050, 1000, 1000), Some(1050));
        assert_eq!(rounded(1050, 2500, 1000), Some(2625));
        assert_eq!(rounded(25, 10_000, 10_000), Some(25));
        assert_eq!(rounded(1, 5000, 10_000), Some(1));
        assert_eq!(rounded(3, 1667, 10_000), Some(1));
        assert_eq!(rounded(0, 10_000, 10_000), Some(0));
        assert_eq!(rounded(1_000_000_000_000_000, 1000, 1000), None);
    }
}
