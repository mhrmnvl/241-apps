use jiff::civil::date;
use platform_core::time::{check_date_range, parse_flexible_date};

#[test]
fn reads_every_accepted_form_as_the_jakarta_date() {
    for raw in [
        "2026-12-22",
        " 2026-12-22 ",
        "2026-12-22T00:30:00+07:00",
        "2026-12-21T17:30:00Z",
        "2026-12-22T10:00:00",
        "2026-12-22 10:00:00",
    ] {
        assert_eq!(parse_flexible_date(raw), Some(date(2026, 12, 22)), "{raw}");
    }
}

#[test]
fn rejects_invalid_input() {
    for raw in ["2026-02-30", "22/12/2026", "", "2026-12-22junk"] {
        assert_eq!(parse_flexible_date(raw), None, "{raw}");
    }
}

#[test]
fn a_date_range_counts_both_ends() {
    let start = date(2026, 1, 1);
    for (end, max_days, accepted) in [
        (date(2026, 1, 1), 1, true),
        (date(2026, 12, 31), 365, true),
        (date(2027, 1, 1), 365, false),
        (date(2025, 12, 31), 365, false),
    ] {
        assert_eq!(
            check_date_range(start, end, max_days).is_ok(),
            accepted,
            "{end}"
        );
    }
}
