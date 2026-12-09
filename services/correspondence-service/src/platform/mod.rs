pub mod academic_lookup;
pub mod hr_lookup;
pub mod identity_lookup;
pub mod student_lookup;
pub mod ttl_cache;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookupOutcome<T> {
    pub data: T,
    pub degraded: bool,
}

impl<T> LookupOutcome<T> {
    pub const fn ok(data: T) -> Self {
        Self {
            data,
            degraded: false,
        }
    }

    pub const fn degraded(data: T) -> Self {
        Self {
            data,
            degraded: true,
        }
    }
}

pub(crate) fn normalize_optional_url(raw: Option<String>) -> Option<String> {
    raw.and_then(|value| {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            None
        } else if trimmed.len() == value.len() {
            Some(value)
        } else {
            Some(trimmed.to_owned())
        }
    })
}
