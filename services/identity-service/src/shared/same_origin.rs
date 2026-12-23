use std::collections::HashSet;

use axum::http::HeaderMap;
use axum::http::header::{HOST, ORIGIN};
use platform_core::error::AppError;

#[derive(Clone)]
pub struct SameOriginChecker {
    is_prod: bool,
    dev_allowed_origins: HashSet<String>,
}

impl SameOriginChecker {
    pub fn new(
        is_prod: bool,
        frontend_urls: Vec<String>,
        sso_accounts_origin: String,
        sso_app_origins: Vec<String>,
    ) -> Self {
        let mut dev_allowed_origins = HashSet::new();
        for raw in frontend_urls
            .into_iter()
            .chain(std::iter::once(sso_accounts_origin))
            .chain(sso_app_origins)
        {
            if let Ok(parsed) = reqwest::Url::parse(&raw) {
                dev_allowed_origins.insert(parsed.origin().ascii_serialization());
            }
        }
        Self {
            is_prod,
            dev_allowed_origins,
        }
    }

    pub fn check(&self, headers: &HeaderMap) -> Result<(), AppError> {
        let origin = headers
            .get(ORIGIN)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .ok_or_else(|| AppError::forbidden("Permintaan dari situs lain ditolak"))?;
        let host = headers
            .get(HOST)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .ok_or_else(|| AppError::forbidden("Permintaan dari situs lain ditolak"))?;

        if self.is_prod {
            if origin == format!("https://{host}") {
                return Ok(());
            }
            return Err(AppError::forbidden("Permintaan dari situs lain ditolak"));
        }

        if origin == format!("http://{host}") || self.dev_allowed_origins.contains(origin) {
            return Ok(());
        }
        Err(AppError::forbidden("Permintaan dari situs lain ditolak"))
    }
}
