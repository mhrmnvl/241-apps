use std::collections::HashSet;

use platform_core::error::AppError;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

pub mod account_provisioning;
pub mod option_lists;
pub mod reference_lookup;
pub mod region_lookup;
pub mod student_enrollment;

#[derive(Deserialize)]
pub(crate) struct DataEnvelope<T> {
    pub data: T,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ErrorMessageWire {
    Single(String),
    Many(Vec<String>),
}

#[derive(Deserialize)]
struct UpstreamErrorWire {
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    message: Option<ErrorMessageWire>,
}

pub(crate) fn normalize_base_url(raw: &str) -> String {
    raw.trim().trim_end_matches('/').to_owned()
}

pub(crate) fn dedup_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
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
    service_label: &str,
) -> Result<T, AppError> {
    let bytes = resp.bytes().await.map_err(|err| {
        tracing::error!(path = %path, error = %err, service = %service_label, "upstream read failed");
        AppError::service_unavailable(format!("Respons {service_label} tidak dapat dibaca"))
    })?;
    let parsed: DataEnvelope<T> = serde_json::from_slice(&bytes).map_err(|err| {
        tracing::error!(path = %path, error = %err, service = %service_label, "upstream invalid json");
        AppError::service_unavailable(format!("Respons {service_label} tidak valid"))
    })?;
    Ok(parsed.data)
}

pub(crate) async fn parse_upstream_error(
    resp: reqwest::Response,
    fallback_message: &str,
) -> (Option<String>, String) {
    let payload = resp
        .bytes()
        .await
        .ok()
        .and_then(|bytes| serde_json::from_slice::<UpstreamErrorWire>(&bytes).ok());
    let code = payload
        .as_ref()
        .and_then(|item| item.code.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let message = payload
        .and_then(|item| item.message)
        .and_then(flatten_error_message)
        .unwrap_or_else(|| fallback_message.to_owned());
    (code, message)
}

fn flatten_error_message(raw: ErrorMessageWire) -> Option<String> {
    let text = match raw {
        ErrorMessageWire::Single(single) => single,
        ErrorMessageWire::Many(many) => many.join("; "),
    };
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}
