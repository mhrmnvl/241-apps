pub mod academic_lookup;
pub mod employee_lookup;
pub mod identity_lookup;
pub mod student_lookup;

use platform_core::error::AppError;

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

    pub fn answered(self) -> Result<T, AppError> {
        if self.degraded {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self.data)
    }
}

pub(crate) async fn answer_or_default<T: Default>(
    service: &str,
    answer: Option<impl Future<Output = Result<T, AppError>>>,
) -> LookupOutcome<T> {
    let Some(answer) = answer else {
        tracing::warn!(
            service,
            "service address is not configured; degrading lookup"
        );
        return LookupOutcome::degraded(T::default());
    };
    match answer.await {
        Ok(data) => LookupOutcome::ok(data),
        Err(err) => {
            tracing::warn!(service, error = %err, "lookup failed; degrading");
            LookupOutcome::degraded(T::default())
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
