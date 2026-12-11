use std::fmt::Write as _;

use chrono::{DateTime, Utc};
use hmac::{Hmac, KeyInit, Mac};
use platform_core::error::AppError;
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

#[expect(clippy::too_many_arguments, reason = "SigV4 query presign inputs")]
pub fn presign_get_url(
    public_endpoint: &str,
    region: &str,
    bucket: &str,
    access_key: &str,
    secret_key: &str,
    key: &str,
    expires_secs: u64,
    now: DateTime<Utc>,
) -> Result<String, AppError> {
    let base = build_object_url(public_endpoint, bucket, key)?;
    let host = host_header(&base)?;
    let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
    let date_stamp = now.format("%Y%m%d").to_string();
    let scope = format!("{date_stamp}/{region}/s3/aws4_request");
    let credential = format!("{access_key}/{scope}");
    let expires = expires_secs.clamp(1, 604_800).to_string();

    let params = [
        ("X-Amz-Algorithm", "AWS4-HMAC-SHA256"),
        ("X-Amz-Credential", credential.as_str()),
        ("X-Amz-Date", amz_date.as_str()),
        ("X-Amz-Expires", expires.as_str()),
        ("X-Amz-SignedHeaders", "host"),
    ];
    let canonical_query = params
        .iter()
        .map(|(k, v)| format!("{}={}", uri_encode(k.as_bytes()), uri_encode(v.as_bytes())))
        .collect::<Vec<_>>()
        .join("&");

    let canonical_uri = base.path();
    let canonical_request =
        format!("GET\n{canonical_uri}\n{canonical_query}\nhost:{host}\n\nhost\nUNSIGNED-PAYLOAD");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );
    let signing_key = derive_signing_key(secret_key, &date_stamp, region)?;
    let signature = hex_lower(&hmac_sha256(&signing_key, string_to_sign.as_bytes())?);
    Ok(format!(
        "{base}?{canonical_query}&X-Amz-Signature={signature}"
    ))
}

fn build_object_url(endpoint: &str, bucket: &str, key: &str) -> Result<reqwest::Url, AppError> {
    let clean_ep = endpoint.trim_end_matches('/');
    let clean_bucket = bucket.trim_matches('/');
    let clean_key = key.trim_start_matches('/');
    if clean_key.is_empty() {
        return Err(AppError::bad_request("Key objek S3 tidak boleh kosong"));
    }
    let encoded_key = encode_segments(clean_key);
    let raw = if clean_bucket.is_empty() {
        format!("{clean_ep}/{encoded_key}")
    } else {
        format!("{clean_ep}/{}/{encoded_key}", encode_segments(clean_bucket))
    };
    reqwest::Url::parse(&raw).map_err(|_| AppError::internal("Konfigurasi endpoint S3 tidak valid"))
}

fn host_header(url: &reqwest::Url) -> Result<String, AppError> {
    let host = url
        .host_str()
        .ok_or_else(|| AppError::internal("URL S3 tidak memiliki host"))?;
    Ok(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    })
}

fn derive_signing_key(secret: &str, date_stamp: &str, region: &str) -> Result<Vec<u8>, AppError> {
    let initial = format!("AWS4{secret}");
    let k_date = hmac_sha256(initial.as_bytes(), date_stamp.as_bytes())?;
    let k_region = hmac_sha256(&k_date, region.as_bytes())?;
    let k_service = hmac_sha256(&k_region, b"s3")?;
    hmac_sha256(&k_service, b"aws4_request")
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    hex_lower(&Sha256::digest(bytes))
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> Result<Vec<u8>, AppError> {
    let mut mac = HmacSha256::new_from_slice(key)
        .map_err(|_| AppError::internal("Gagal inisialisasi kunci HMAC SigV4"))?;
    mac.update(msg);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn encode_segments(path: &str) -> String {
    path.split('/')
        .map(|seg| uri_encode(seg.as_bytes()))
        .collect::<Vec<_>>()
        .join("/")
}

fn uri_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(bytes.len());
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 0x0F)]));
        }
    }
    out
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}
