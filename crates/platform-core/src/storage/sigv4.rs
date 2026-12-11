use std::collections::BTreeMap;
use std::fmt::Write as _;

use chrono::{DateTime, Utc};
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

use crate::error::AppError;

type HmacSha256 = Hmac<Sha256>;

pub struct SigV4Input<'a> {
    pub method: &'a str,
    pub url: &'a reqwest::Url,
    pub content_type: Option<&'a str>,
    pub payload: &'a [u8],
    pub region: &'a str,
    pub access_key_id: &'a str,
    pub secret_access_key: &'a str,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedRequest {
    pub authorization: String,
    pub amz_date: String,
    pub payload_sha256: String,
    pub host: String,
}

pub fn sign_request(input: &SigV4Input<'_>) -> Result<SignedRequest, AppError> {
    let host = host_header(input.url)?;
    let amz_date = input.timestamp.format("%Y%m%dT%H%M%SZ").to_string();
    let date_stamp = input.timestamp.format("%Y%m%d").to_string();
    let payload_sha256 = sha256_hex(input.payload);
    let (canonical_headers, signed_headers) =
        build_headers(&host, &payload_sha256, &amz_date, input.content_type);

    let canonical_request = format!(
        "{}\n{}\n{}\n{}\n{}\n{}",
        input.method,
        canonical_uri(input.url.path()),
        canonical_query(input.url.query()),
        canonical_headers,
        signed_headers,
        payload_sha256
    );

    let scope = format!("{date_stamp}/{}/s3/aws4_request", input.region);
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );
    let signing_key = derive_signing_key(input.secret_access_key, &date_stamp, input.region)?;
    let signature = hex_lower(&hmac_sha256(&signing_key, string_to_sign.as_bytes())?);
    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed_headers}, Signature={signature}",
        input.access_key_id
    );

    Ok(SignedRequest {
        authorization,
        amz_date,
        payload_sha256,
        host,
    })
}

pub fn encode_s3_key(key: &str) -> String {
    key.trim_start_matches('/')
        .split('/')
        .map(|seg| uri_encode_bytes(seg.as_bytes()))
        .collect::<Vec<_>>()
        .join("/")
}

fn build_headers(
    host: &str,
    payload_sha256: &str,
    amz_date: &str,
    content_type: Option<&str>,
) -> (String, String) {
    let mut headers = BTreeMap::new();
    headers.insert("host", host);
    headers.insert("x-amz-content-sha256", payload_sha256);
    headers.insert("x-amz-date", amz_date);
    if let Some(ct) = content_type {
        headers.insert("content-type", ct.trim());
    }

    let mut canonical = String::new();
    let mut signed = Vec::with_capacity(headers.len());
    for (name, value) in headers {
        let _ = writeln!(canonical, "{name}:{value}");
        signed.push(name);
    }
    (canonical, signed.join(";"))
}

fn derive_signing_key(secret: &str, date_stamp: &str, region: &str) -> Result<Vec<u8>, AppError> {
    let initial = format!("AWS4{secret}");
    let k_date = hmac_sha256(initial.as_bytes(), date_stamp.as_bytes())?;
    let k_region = hmac_sha256(&k_date, region.as_bytes())?;
    let k_service = hmac_sha256(&k_region, b"s3")?;
    hmac_sha256(&k_service, b"aws4_request")
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> Result<Vec<u8>, AppError> {
    let mut mac = HmacSha256::new_from_slice(key)
        .map_err(|_| AppError::internal("Failed to initialize SigV4 HMAC key"))?;
    mac.update(msg);
    Ok(mac.finalize().into_bytes().to_vec())
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    hex_lower(&Sha256::digest(bytes))
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn host_header(url: &reqwest::Url) -> Result<String, AppError> {
    let host = url
        .host_str()
        .ok_or_else(|| AppError::internal("S3 request URL is missing a host"))?;
    Ok(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    })
}

fn canonical_uri(raw_path: &str) -> String {
    if raw_path.is_empty() {
        return "/".to_owned();
    }
    let joined = raw_path
        .split('/')
        .map(|seg| uri_encode_bytes(&percent_decode_bytes(seg)))
        .collect::<Vec<_>>()
        .join("/");
    if joined.starts_with('/') {
        joined
    } else {
        format!("/{joined}")
    }
}

fn canonical_query(raw_query: Option<&str>) -> String {
    let Some(query) = raw_query.filter(|q| !q.is_empty()) else {
        return String::new();
    };
    let mut pairs: Vec<(String, String)> = query
        .split('&')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (k, v) = part.split_once('=').unwrap_or((part, ""));
            (
                uri_encode_bytes(&percent_decode_bytes(k)),
                uri_encode_bytes(&percent_decode_bytes(v)),
            )
        })
        .collect();
    pairs.sort();
    pairs
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
}

fn uri_encode_bytes(bytes: &[u8]) -> String {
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

fn percent_decode_bytes(input: &str) -> Vec<u8> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn signs_put_request_matching_reference_vector() -> TestResult {
        let url = reqwest::Url::parse("https://examplebucket.s3.amazonaws.com/test.txt")?;
        let timestamp = Utc
            .with_ymd_and_hms(2013, 5, 24, 0, 0, 0)
            .single()
            .ok_or("invalid timestamp")?;
        let signed = sign_request(&SigV4Input {
            method: "PUT",
            url: &url,
            content_type: Some("text/plain"),
            payload: b"Welcome to Amazon S3.",
            region: "us-east-1",
            access_key_id: "AKIAIOSFODNN7EXAMPLE",
            secret_access_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            timestamp,
        })?;

        assert_eq!(signed.host, "examplebucket.s3.amazonaws.com");
        assert_eq!(signed.amz_date, "20130524T000000Z");
        assert_eq!(
            signed.payload_sha256,
            "44ce7dd67c959e0d3524ffac1771dfbba87d2b6b4b4e99e42034a8b803f8b072"
        );
        assert_eq!(
            signed.authorization,
            "AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request, SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date, Signature=9040f730d5bd1ab66892fac6d3495f8df3be2ccf6fcc454c4f2c2b843a4ef64e"
        );
        Ok(())
    }

    #[test]
    fn handles_explicit_port_and_encoded_path_segments() -> TestResult {
        let encoded_key = encode_s3_key("folder 1/a+b 100%.pdf");
        assert_eq!(encoded_key, "folder%201/a%2Bb%20100%25.pdf");

        let url = reqwest::Url::parse("http://127.0.0.1:9000/my-bucket/folder 1/a+b.pdf")?;
        let timestamp = Utc
            .with_ymd_and_hms(2026, 12, 8, 8, 30, 0)
            .single()
            .ok_or("invalid timestamp")?;
        let signed = sign_request(&SigV4Input {
            method: "GET",
            url: &url,
            content_type: None,
            payload: b"",
            region: "ap-southeast-1",
            access_key_id: "testkey",
            secret_access_key: "testsecret",
            timestamp,
        })?;

        assert_eq!(signed.host, "127.0.0.1:9000");
        assert_eq!(signed.amz_date, "20261208T083000Z");
        assert_eq!(
            signed.payload_sha256,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            signed.authorization,
            "AWS4-HMAC-SHA256 Credential=testkey/20261208/ap-southeast-1/s3/aws4_request, SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature=03d26cbc303fd521a7638df3dbd3fbde8058f9f1fa6ba22d170e25ede82286a9"
        );
        Ok(())
    }

    #[test]
    fn canonicalizes_and_sorts_query_parameters() -> TestResult {
        let url =
            reqwest::Url::parse("http://127.0.0.1:9000/my-bucket?prefix=cases/2026 1&list-type=2")?;
        let timestamp = Utc
            .with_ymd_and_hms(2026, 12, 8, 8, 30, 0)
            .single()
            .ok_or("invalid timestamp")?;
        let signed = sign_request(&SigV4Input {
            method: "GET",
            url: &url,
            content_type: None,
            payload: b"",
            region: "us-east-1",
            access_key_id: "ak",
            secret_access_key: "sk",
            timestamp,
        })?;

        assert_eq!(
            signed.authorization,
            "AWS4-HMAC-SHA256 Credential=ak/20261208/us-east-1/s3/aws4_request, SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature=7f4249d9f7a8442e5b5af6dbc3689313b34a30d460298f475ce62e65455b194d"
        );
        Ok(())
    }
}
