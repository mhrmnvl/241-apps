use std::collections::HashMap;

use jiff::Timestamp;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[expect(clippy::too_many_arguments, reason = "compact SigV4 test vectors")]
fn presign_get_url(
    endpoint: &str,
    region: &str,
    bucket: &str,
    access_key_id: &str,
    secret_access_key: &str,
    key: &str,
    expires_secs: u64,
    now: Timestamp,
) -> Result<String, platform_core::error::AppError> {
    let config = platform_core::storage::S3StorageConfig {
        endpoint: endpoint.to_owned(),
        region: region.to_owned(),
        bucket: bucket.to_owned(),
        access_key_id: access_key_id.to_owned(),
        secret_access_key: secret_access_key.to_owned(),
    };
    let expires = std::time::Duration::from_secs(expires_secs);
    platform_core::storage::presign_get(&config, key, expires, now)
}

fn assert_aws_sigv4_ref_vector(ref_ts: Timestamp) -> TestResult {
    let aws_ref = presign_get_url(
        "https://examplebucket.s3.amazonaws.com",
        "us-east-1",
        "",
        "AKIAIOSFODNN7EXAMPLE",
        "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
        "test.txt",
        86_400,
        ref_ts,
    )?;
    assert!(aws_ref.contains(
        "X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
    ));
    Ok(())
}

#[test]
fn s3_presign_matches_sigv4_query_format_and_respects_public_endpoint() -> TestResult {
    let ref_ts: Timestamp = "2013-05-24T00:00:00Z".parse()?;
    assert_aws_sigv4_ref_vector(ref_ts)?;

    let url = presign_get_url(
        "https://cdn.mts241.sch.id:8443/",
        "ap-southeast-1",
        "portal-bucket",
        "ak",
        "sk",
        "portal/files/Foto Kegiatan/file 1+2.jpg",
        0,
        ref_ts,
    )?;
    let url_repeat = presign_get_url(
        "https://cdn.mts241.sch.id:8443/",
        "ap-southeast-1",
        "portal-bucket",
        "ak",
        "sk",
        "portal/files/Foto Kegiatan/file 1+2.jpg",
        0,
        ref_ts,
    )?;
    assert_eq!(url, url_repeat);
    assert!(url.starts_with(
        "https://cdn.mts241.sch.id:8443/portal-bucket/portal/files/Foto%20Kegiatan/file%201%2B2.jpg?"
    ));
    assert_presign_query_fields(&url)?;

    let clamped_high = presign_get_url(
        "https://cdn.mts241.sch.id",
        "us-east-1",
        "b",
        "ak",
        "sk",
        "k.jpg",
        999_999,
        ref_ts,
    )?;
    assert!(clamped_high.contains("X-Amz-Expires=604800"));
    Ok(())
}

fn assert_presign_query_fields(url: &str) -> TestResult {
    let parsed = reqwest::Url::parse(url)?;
    let query: HashMap<String, String> = parsed.query_pairs().into_owned().collect();
    assert_eq!(
        query.get("X-Amz-Algorithm").map(String::as_str),
        Some("AWS4-HMAC-SHA256")
    );
    assert_eq!(
        query.get("X-Amz-Credential").map(String::as_str),
        Some("ak/20130524/ap-southeast-1/s3/aws4_request")
    );
    assert_eq!(
        query.get("X-Amz-Date").map(String::as_str),
        Some("20130524T000000Z")
    );
    assert_eq!(query.get("X-Amz-Expires").map(String::as_str), Some("1"));
    assert_eq!(
        query.get("X-Amz-SignedHeaders").map(String::as_str),
        Some("host")
    );
    assert_eq!(query.get("X-Amz-Signature").map(String::len), Some(64));
    Ok(())
}
