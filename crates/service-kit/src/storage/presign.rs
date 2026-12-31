use std::time::Duration;

use jiff::Timestamp;

use super::S3StorageConfig;
use super::pdf_name::inline_pdf;
use super::sigv4::{
    derive_signing_key, encode_s3_key, hex_lower, hmac_sha256, host_header, sha256_hex,
    uri_encode_bytes,
};
use crate::error::AppError;

const MAX_EXPIRY_SECS: u64 = 604_800;

pub fn presign_get(
    config: &S3StorageConfig,
    key: &str,
    expires: Duration,
    now: Timestamp,
) -> Result<String, AppError> {
    presign(config, key, expires, now, None)
}

pub fn presign_get_pdf(
    config: &S3StorageConfig,
    key: &str,
    original_name: &str,
    expires: Duration,
    now: Timestamp,
) -> Result<String, AppError> {
    let disposition = inline_pdf(original_name);
    presign(config, key, expires, now, Some(&disposition))
}

fn presign(
    config: &S3StorageConfig,
    key: &str,
    expires: Duration,
    now: Timestamp,
    disposition: Option<&str>,
) -> Result<String, AppError> {
    let base = object_url(config, key)?;
    let host = host_header(&base)?;
    let amz_date = now.strftime("%Y%m%dT%H%M%SZ").to_string();
    let date_stamp = now.strftime("%Y%m%d").to_string();
    let scope = format!("{date_stamp}/{}/s3/aws4_request", config.region);
    let credential = format!("{}/{scope}", config.access_key_id);
    let expires = expires.as_secs().clamp(1, MAX_EXPIRY_SECS).to_string();
    let query = [
        ("X-Amz-Algorithm", "AWS4-HMAC-SHA256"),
        ("X-Amz-Credential", credential.as_str()),
        ("X-Amz-Date", amz_date.as_str()),
        ("X-Amz-Expires", expires.as_str()),
        ("X-Amz-SignedHeaders", "host"),
    ]
    .into_iter()
    .chain(disposition.map(|value| ("response-content-disposition", value)))
    .map(|(name, value)| {
        format!(
            "{}={}",
            uri_encode_bytes(name.as_bytes()),
            uri_encode_bytes(value.as_bytes())
        )
    })
    .collect::<Vec<_>>()
    .join("&");
    let canonical = format!(
        "GET\n{}\n{query}\nhost:{host}\n\nhost\nUNSIGNED-PAYLOAD",
        base.path()
    );
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        sha256_hex(canonical.as_bytes())
    );
    let signing_key = derive_signing_key(&config.secret_access_key, &date_stamp, &config.region)?;
    let signature = hex_lower(&hmac_sha256(&signing_key, string_to_sign.as_bytes())?);
    Ok(format!("{base}?{query}&X-Amz-Signature={signature}"))
}

fn object_url(config: &S3StorageConfig, key: &str) -> Result<reqwest::Url, AppError> {
    let endpoint = config.endpoint.trim_end_matches('/');
    let bucket = config.bucket.trim_matches('/');
    let key = encode_s3_key(key);
    if key.is_empty() {
        return Err(AppError::bad_request("OBJECT_KEY_REQUIRED"));
    }
    let raw = if bucket.is_empty() {
        format!("{endpoint}/{key}")
    } else {
        format!("{endpoint}/{}/{key}", encode_s3_key(bucket))
    };
    reqwest::Url::parse(&raw).map_err(|_| AppError::internal("invalid S3 endpoint"))
}
