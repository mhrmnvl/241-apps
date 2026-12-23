use std::collections::HashSet;

use platform_core::error::AppError;
use serde::Deserialize;
use serde::de::DeserializeOwned;

pub mod account_provisioning;
pub mod option_lists;
pub mod reference_lookup;
pub mod region_lookup;
pub mod student_enrollment;

#[derive(Deserialize)]
pub(crate) struct DataEnvelope<T> {
    pub data: T,
}

pub(crate) fn normalize_base_url(raw: &str) -> String {
    raw.trim().trim_end_matches('/').to_owned()
}

pub(crate) fn dedup_strings(values: &[String]) -> Vec<String> {
    let mut seen = HashSet::with_capacity(values.len());
    let mut unique = Vec::with_capacity(values.len());
    for item in values {
        if seen.insert(item.as_str()) {
            unique.push(item.clone());
        }
    }
    unique
}

pub(crate) async fn parse_data_envelope<T: DeserializeOwned>(
    resp: reqwest::Response,
    path: &str,
    service: &str,
) -> Result<T, AppError> {
    let bytes = resp.bytes().await.map_err(|err| {
        tracing::error!(path = %path, error = %err, service, "upstream read failed");
        AppError::service_unavailable("UPSTREAM_UNREADABLE")
    })?;
    let parsed: DataEnvelope<T> = serde_json::from_slice(&bytes).map_err(|err| {
        tracing::error!(path = %path, error = %err, service, "upstream invalid json");
        AppError::service_unavailable("UPSTREAM_UNREADABLE")
    })?;
    Ok(parsed.data)
}
