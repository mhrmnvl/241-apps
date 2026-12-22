use jiff::civil::date;
use platform_core::time::parse_flexible_date;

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
