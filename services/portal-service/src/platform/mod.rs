pub mod profile_lookup;
pub mod school_snapshot;
pub mod ttl_cache;

pub(crate) fn normalize_required_url(raw: String) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.len() == raw.len() {
        raw
    } else {
        trimmed.to_owned()
    }
}

pub(crate) fn normalize_optional_url(raw: Option<String>) -> Option<String> {
    raw.and_then(|value| {
        let normalized = normalize_required_url(value);
        if normalized.is_empty() {
            None
        } else {
            Some(normalized)
        }
    })
}
