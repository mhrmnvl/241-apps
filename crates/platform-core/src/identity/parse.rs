use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::AppError;
use crate::identity::Identity;
use crate::provisioning::PROVISIONING_HEADER;

#[derive(Serialize)]
struct IntrospectRequest<'a> {
    token: &'a str,
}

#[derive(Deserialize)]
struct RawIntrospectEnvelope {
    data: serde_json::Value,
}

pub(super) async fn fetch_introspect(
    http: &reqwest::Client,
    base_url: &str,
    provisioning_token: &str,
    timeout: Duration,
    access_token: &str,
) -> Result<Option<Identity>, AppError> {
    let url = format!("{base_url}/auth/introspect");
    let resp = http
        .post(&url)
        .header(PROVISIONING_HEADER, provisioning_token)
        .timeout(timeout)
        .json(&IntrospectRequest {
            token: access_token,
        })
        .send()
        .await
        .map_err(|err| {
            tracing::error!(error = %err, "identity-service introspect failed");
            AppError::service_unavailable(
                "The identity service could not be reached, so this request cannot be authorized.",
            )
        })?;

    if !resp.status().is_success() {
        tracing::error!(
            status = resp.status().as_u16(),
            "identity-service rejected introspect"
        );
        return Err(AppError::service_unavailable(
            "The identity service could not answer, so this request cannot be authorized.",
        ));
    }

    let raw: RawIntrospectEnvelope = resp.json().await.map_err(|_| {
        AppError::service_unavailable("The identity service returned an invalid response.")
    })?;
    parse_introspect_data(&raw.data)
}

pub(super) fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    format!("{digest:x}")
}

pub(super) fn parse_introspect_data(
    data: &serde_json::Value,
) -> Result<Option<Identity>, AppError> {
    let invalid =
        || AppError::service_unavailable("The identity service returned an invalid response.");
    let active = data
        .get("active")
        .and_then(serde_json::Value::as_bool)
        .ok_or_else(invalid)?;
    if !active {
        return Ok(None);
    }
    let user_id = read_non_empty_str(data, "userId").ok_or_else(invalid)?;
    let identifier = data
        .get("identifier")
        .and_then(serde_json::Value::as_str)
        .map(ToOwned::to_owned)
        .ok_or_else(invalid)?;
    let session_id = read_non_empty_str(data, "sessionId").ok_or_else(invalid)?;
    let roles = read_string_array(data, "roles").ok_or_else(invalid)?;
    let permissions = read_string_array(data, "permissions").ok_or_else(invalid)?;
    Ok(Some(Identity {
        user_id,
        identifier,
        session_id,
        roles,
        permissions,
    }))
}

fn read_non_empty_str(data: &serde_json::Value, key: &str) -> Option<String> {
    data.get(key)
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn read_string_array(data: &serde_json::Value, key: &str) -> Option<Vec<String>> {
    data.get(key)?
        .as_array()?
        .iter()
        .map(|item| item.as_str().map(ToOwned::to_owned))
        .collect()
}
