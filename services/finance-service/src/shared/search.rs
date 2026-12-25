use platform_core::error::AppError;
use platform_core::sql::contains_pattern;

const MAX_SEARCH_LEN: usize = 100;

pub fn search_term(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_SEARCH_LEN {
        return Err(AppError::bad_request("SEARCH_TOO_LONG").with("max", MAX_SEARCH_LEN));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn search_pattern(raw: Option<&str>) -> Result<Option<String>, AppError> {
    Ok(contains_pattern(search_term(raw)?.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_up_to_the_limit_and_refuses_one_more() {
        assert!(matches!(search_term(None), Ok(None)));
        assert!(matches!(search_term(Some("  ")), Ok(None)));
        let longest = "a".repeat(MAX_SEARCH_LEN);
        assert!(matches!(search_term(Some(&longest)), Ok(Some(term)) if term == longest));
        assert!(search_term(Some(&"a".repeat(MAX_SEARCH_LEN + 1))).is_err());
    }

    #[test]
    fn escapes_wildcards_in_the_pattern() {
        assert!(matches!(search_pattern(Some(" 5% ")), Ok(Some(p)) if p == "%5\\%%"));
    }
}
