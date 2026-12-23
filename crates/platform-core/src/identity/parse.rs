use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::identity::Identity;
use crate::provisioning::PROVISIONING_HEADER;
use crate::storage::sigv4::sha256_hex;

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
                "Layanan akun tidak dapat dihubungi sehingga akses Anda belum dapat diperiksa. Coba lagi sebentar.",
            )
        })?;

    if !resp.status().is_success() {
        tracing::error!(
            status = resp.status().as_u16(),
            "identity-service rejected introspect"
        );
        return Err(AppError::service_unavailable(
            "Layanan akun sedang bermasalah sehingga akses Anda belum dapat diperiksa. Coba lagi sebentar.",
        ));
    }

    let raw: RawIntrospectEnvelope = resp.json().await.map_err(|_| {
        AppError::service_unavailable(
            "Layanan akun memberi jawaban yang tidak dikenali. Coba lagi sebentar.",
        )
    })?;
    parse_introspect_data(&raw.data)
}

pub(super) fn hash_token(token: &str) -> String {
    sha256_hex(token.as_bytes())
}

pub(super) fn parse_introspect_data(
    data: &serde_json::Value,
) -> Result<Option<Identity>, AppError> {
    let invalid = || {
        AppError::service_unavailable(
            "Layanan akun memberi jawaban yang tidak dikenali. Coba lagi sebentar.",
        )
    };
    let active = data
        .get("active")
        .and_then(serde_json::Value::as_bool)
        .ok_or_else(invalid)?;
    if !active {
        return Ok(None);
    }
    let user_id = read_non_empty_str(data, "userId").ok_or_else(invalid)?;
    let username = data
        .get("username")
        .and_then(serde_json::Value::as_str)
        .map(ToOwned::to_owned)
        .ok_or_else(invalid)?;
    let session_id = read_non_empty_str(data, "sessionId").ok_or_else(invalid)?;
    let roles = read_string_array(data, "roles").ok_or_else(invalid)?;
    let permissions = read_string_array(data, "permissions").ok_or_else(invalid)?;
    Ok(Some(Identity {
        user_id,
        username,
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
