use chrono::{Datelike, NaiveDate};

const ROMAN_MONTHS: [&str; 12] = [
    "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII",
];

pub fn resolve_number_pattern<'a>(
    category_pattern: Option<&'a str>,
    default_pattern: &'a str,
) -> &'a str {
    category_pattern
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(default_pattern)
}

pub fn format_letter_number(
    pattern: &str,
    sequence: i32,
    padding: i32,
    institution_code: &str,
    category_code: &str,
    letter_date: NaiveDate,
) -> String {
    let width = usize::try_from(padding.max(1)).unwrap_or(1);
    let seq = format!("{sequence:0width$}");
    let month_num = letter_date.month();
    let month_idx = usize::try_from(month_num.saturating_sub(1)).unwrap_or(0);
    let roman_month = ROMAN_MONTHS.get(month_idx).copied().unwrap_or("I");
    let month = format!("{month_num:02}");
    let year = letter_date.year().to_string();
    pattern
        .replace("{seq}", &seq)
        .replace("{inst}", institution_code)
        .replace("{code}", category_code)
        .replace("{romanMonth}", roman_month)
        .replace("{month}", &month)
        .replace("{year}", &year)
}
