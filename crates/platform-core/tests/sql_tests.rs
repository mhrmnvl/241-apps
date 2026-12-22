use platform_core::sql::contains_pattern;

#[test]
fn escapes_like_wildcards_and_trims() {
    assert_eq!(contains_pattern(Some(" 50% ")).as_deref(), Some(r"%50\%%"));
    assert_eq!(contains_pattern(Some("a_b")).as_deref(), Some(r"%a\_b%"));
    assert_eq!(contains_pattern(Some(r"a\b")).as_deref(), Some(r"%a\\b%"));
}

#[test]
fn blank_search_is_no_filter() {
    assert_eq!(contains_pattern(Some("   ")), None);
    assert_eq!(contains_pattern(None), None);
}
