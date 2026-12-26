//! Compact number formatting shared by clicker games.

const SUFFIXES: [&str; 21] = [
    "", "K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc", "No", "Dc", "UDc", "DDc", "TDc", "QaDc",
    "QiDc", "SxDc", "SpDc", "OcDc", "NoDc",
];

/// Compact number with K/M/B/... suffixes, used for costs and large scores.
/// Falls back to scientific notation past the suffix table.
///
/// ```
/// use clicker_core::format_count;
///
/// assert_eq!(format_count(2_500_000.0), "2.5M");
/// ```
pub fn format_count(value: f64) -> String {
    if !value.is_finite() {
        return "MAX".to_string();
    }
    let value = value.max(0.0);
    if value < 1_000.0 {
        return format!("{value:.0}");
    }

    let mut tier = 0usize;
    let mut scale = 1.0_f64;
    while value >= scale * 1_000.0 && tier < SUFFIXES.len() - 1 {
        scale *= 1_000.0;
        tier += 1;
    }
    let scaled = value / scale;
    if scaled >= 1_000.0 {
        return format!("{value:.2e}");
    }

    format!("{}{}", trim_decimal(scaled, 2), SUFFIXES[tier])
}

/// A fixed number of decimals under 1000, compact suffix above that.
pub fn format_decimal(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return "MAX".to_string();
    }
    let value = value.max(0.0);
    if value < 1_000.0 {
        format!("{value:.decimals$}")
    } else {
        format_count(value)
    }
}

/// Group an integer with commas, e.g. `12345` becomes `12,345`.
pub fn group_thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn trim_decimal(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if !text.contains('.') {
        return text;
    }
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting_is_readable_at_every_scale() {
        assert_eq!(format_count(12.0), "12");
        assert_eq!(format_count(1_500.0), "1.5K");
        assert_eq!(format_count(2_500_000.0), "2.5M");
        assert_eq!(format_count(1.0e15), "1Qa");
        assert_eq!(format_count(1.0e18), "1Qi");
        assert_eq!(format_count(1.0e30), "1No");
        assert_eq!(format_count(1.0e66), "1.00e66");
        assert_eq!(format_count(f64::INFINITY), "MAX");
        assert_eq!(format_decimal(2.34, 1), "2.3");
        assert_eq!(format_decimal(0.0, 1), "0.0");
    }

    #[test]
    fn large_numbers_are_grouped() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1_000), "1,000");
        assert_eq!(group_thousands(12_345_678), "12,345,678");
    }
}
