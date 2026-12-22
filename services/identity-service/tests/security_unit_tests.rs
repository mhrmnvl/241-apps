use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use axum::body::to_bytes;
use axum::http::header::{COOKIE, HOST, ORIGIN};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use base64::Engine as _;
use base64::engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit, Mac};
use identity_service::shared::cookies::{
    app_cookie_name, build_clear_cookie, build_session_cookie, central_cookie_name, read_cookie,
};
use identity_service::shared::jwt::{JwtManager, constant_time_eq, sha256_hex};
use identity_service::shared::password::{
    PasswordHasher, random_readable_password, validate_provisioned_hash,
};
use identity_service::shared::rate_limit::{RateLimiter, auth_secret_subject};
use identity_service::shared::same_origin::SameOriginChecker;
use identity_service::shared::sha256_bytes_hex;
use identity_service::shared::upload::{MAX_AVATAR_BYTES, validate_avatar_upload};
use jiff::Timestamp;
use serde_json::Value;
use sha2::Sha256;

type TestResult = Result<(), Box<dyn std::error::Error>>;
type HmacSha256 = Hmac<Sha256>;

fn test_jwt() -> JwtManager {
    JwtManager::new(
        "test-jwt-secret-key-at-least-32-bytes".to_owned(),
        Duration::from_mins(15),
        Duration::from_hours(168),
        Duration::from_hours(720),
    )
}

#[test]
fn jwt_roundtrip_and_permission_budget() -> TestResult {
    let jwt = test_jwt();
    let now = Timestamp::now().as_second();
    let roles = vec!["TEACHER".to_owned()];
    let perms = vec!["users.read".to_owned(), "profiles.read".to_owned()];
    let access = jwt.sign_access("u1", "s1", "guru1", &roles, &perms)?;
    let claims = jwt.verify_access(&access, now)?;
    assert_eq!(claims.sub, "u1");
    assert_eq!(claims.session_id, "s1");
    assert_eq!(claims.username, "guru1");
    assert_eq!(claims.role_codes, roles);
    assert_eq!(claims.permissions, Some(perms));

    let huge_perms: Vec<String> = (0..250)
        .map(|i| format!("module-{i}.permission-read"))
        .collect();
    let compact = jwt.sign_access("u1", "s1", "guru1", &roles, &huge_perms)?;
    assert!(jwt.verify_access(&compact, now)?.permissions.is_none());

    let refresh = jwt.sign_refresh("u1", "s1", "guru1")?;
    assert_eq!(jwt.verify_refresh(&refresh, now)?.sub, "u1");
    assert!(jwt.verify_access(&refresh, now).is_err());
    assert!(jwt.verify_refresh(&access, now).is_err());
    assert!(constant_time_eq("abc", "abc"));
    assert!(!constant_time_eq("abc", "abd"));
    assert_eq!(sha256_hex("").len(), 64);
    Ok(())
}

fn sign_raw_hs256(
    secret: &str,
    header_json: &str,
    payload_json: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let h = URL_SAFE_NO_PAD.encode(header_json.as_bytes());
    let p = URL_SAFE_NO_PAD.encode(payload_json.as_bytes());
    let input = format!("{h}.{p}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())?;
    mac.update(input.as_bytes());
    let sig = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    Ok(format!("{input}.{sig}"))
}

#[test]
fn jwt_rejects_alg_confusion_and_padding() -> TestResult {
    let jwt = test_jwt();
    let secret = "test-jwt-secret-key-at-least-32-bytes";
    let now = 1_700_000_000i64;
    let payload = format!(
        r#"{{"sub":"u1","sessionId":"s1","username":"g","type":"access","roles":[],"iat":{},"exp":{}}}"#,
        now - 10,
        now + 60
    );

    let alg_none = sign_raw_hs256(secret, r#"{"alg":"none","typ":"JWT"}"#, &payload)?;
    assert!(jwt.verify_access(&alg_none, now).is_err());
    let alg_hs512 = sign_raw_hs256(secret, r#"{"alg":"HS512","typ":"JWT"}"#, &payload)?;
    assert!(jwt.verify_access(&alg_hs512, now).is_err());
    let with_crit = sign_raw_hs256(
        secret,
        r#"{"alg":"HS256","typ":"JWT","crit":["exp"]}"#,
        &payload,
    )?;
    assert!(jwt.verify_access(&with_crit, now).is_err());

    let h_pad = URL_SAFE.encode(r#"{"alg":"HS256","typ":"JWT"}"#.as_bytes());
    let p_pad = URL_SAFE.encode(payload.as_bytes());
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())?;
    mac.update(format!("{h_pad}.{p_pad}").as_bytes());
    let s_pad = URL_SAFE.encode(mac.finalize().into_bytes());
    assert!(
        jwt.verify_access(&format!("{h_pad}.{p_pad}.{s_pad}"), now)
            .is_err()
    );
    Ok(())
}

#[test]
fn jwt_rejects_expiry_nbf_tampering_and_bad_segments() -> TestResult {
    let jwt = test_jwt();
    let secret = "test-jwt-secret-key-at-least-32-bytes";
    let now = 1_700_000_000i64;
    let hdr = r#"{"alg":"HS256","typ":"JWT"}"#;
    let valid_payload = format!(
        r#"{{"sub":"u1","sessionId":"s1","username":"g","type":"access","roles":[],"iat":{},"exp":{}}}"#,
        now - 10,
        now + 60
    );
    let exact_exp = format!(
        r#"{{"sub":"u1","sessionId":"s1","username":"g","type":"access","roles":[],"iat":{},"exp":{now}}}"#,
        now - 10
    );
    assert!(
        jwt.verify_access(&sign_raw_hs256(secret, hdr, &exact_exp)?, now)
            .is_err()
    );

    let future_nbf = format!(
        r#"{{"sub":"u1","sessionId":"s1","username":"g","type":"access","roles":[],"iat":{now},"nbf":{},"exp":{}}}"#,
        now + 5,
        now + 60
    );
    assert!(
        jwt.verify_access(&sign_raw_hs256(secret, hdr, &future_nbf)?, now)
            .is_err()
    );

    let mut good = sign_raw_hs256(secret, hdr, &valid_payload)?;
    assert!(jwt.verify_access(&good, now).is_ok());
    let last = good.pop().ok_or("missing char")?;
    good.push(if last == 'A' { 'B' } else { 'A' });
    assert!(jwt.verify_access(&good, now).is_err());
    assert!(jwt.verify_access("only.two", now).is_err());
    assert!(jwt.verify_access("a.b.c.d", now).is_err());
    Ok(())
}

#[test]
fn cookies_parse_edge_cases() {
    assert_eq!(app_cookie_name(false), "refresh_token");
    assert_eq!(app_cookie_name(true), "__Host-refresh_token");
    assert_eq!(central_cookie_name(false), "sso_session");
    assert_eq!(central_cookie_name(true), "__Host-sso_session");

    let mut headers = HeaderMap::new();
    headers.append(
        COOKIE,
        HeaderValue::from_static(
            " badseg ; empty= ; refresh_token = \"tok.one\" ; refresh_token=tok.two ",
        ),
    );
    headers.append(COOKIE, HeaderValue::from_static("sso_session=central123"));
    assert_eq!(
        read_cookie(&headers, "refresh_token").as_deref(),
        Some("tok.one")
    );
    assert_eq!(
        read_cookie(&headers, "sso_session").as_deref(),
        Some("central123")
    );
    assert_eq!(read_cookie(&headers, "empty"), None);
}

#[test]
fn cookies_format_dev_vs_prod_and_clear() -> TestResult {
    let prod_cookie = build_session_cookie(true, app_cookie_name(true), "val", 600)?;
    let prod_str = prod_cookie.to_str()?;
    for expected in [
        "__Host-refresh_token=val",
        "HttpOnly",
        "Secure",
        "SameSite=Strict",
        "Path=/",
        "Max-Age=600",
    ] {
        assert!(prod_str.contains(expected), "missing {expected}");
    }
    let dev_cookie = build_session_cookie(false, app_cookie_name(false), "val", 600)?;
    assert!(!dev_cookie.to_str()?.contains("Secure"));
    let clear = build_clear_cookie(true, central_cookie_name(true))?;
    assert!(clear.to_str()?.contains("Max-Age=0"));
    Ok(())
}

#[tokio::test]
async fn password_argon2id_and_bcrypt_dual_verify_with_non_ascii_guard() -> TestResult {
    let hasher = PasswordHasher::new(2);
    let argon_hash = hasher.hash("Rahasia123!").await?;
    assert!(argon_hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    let argon_res = hasher.verify("Rahasia123!", &argon_hash).await?;
    assert!(argon_res.valid);
    assert!(!argon_res.needs_rehash);
    assert!(!hasher.verify("WrongPass", &argon_hash).await?.valid);

    let bcrypt_hash = bcrypt::hash("LegacyPass123!", 4)?;
    let bcrypt_res = hasher.verify("LegacyPass123!", &bcrypt_hash).await?;
    assert!(bcrypt_res.valid);
    assert!(bcrypt_res.needs_rehash);

    let non_ascii = format!("$2b$10${}", "é".repeat(27));
    let safe_res = hasher.verify("anything", &non_ascii).await?;
    assert!(!safe_res.valid);

    assert!(validate_provisioned_hash(&argon_hash).is_ok());
    assert!(validate_provisioned_hash(&bcrypt_hash).is_ok());
    let plain_err = validate_provisioned_hash("plaintext-pass")
        .err()
        .ok_or("expected plaintext rejection")?;
    assert_eq!(plain_err.status_code(), StatusCode::BAD_REQUEST);

    let allowed = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
    for _ in 0..50 {
        let pwd = random_readable_password();
        assert!(pwd.len() >= 12);
        assert!(pwd.chars().all(|c| allowed.contains(c)));
    }
    Ok(())
}

#[test]
fn same_origin_enforces_prod_https() {
    let prod = SameOriginChecker::new(
        true,
        vec!["https://accounts.mts241.sch.id".to_owned()],
        "https://accounts.mts241.sch.id".to_owned(),
        vec!["https://library.mts241.sch.id".to_owned()],
    );
    let mut h = HeaderMap::new();
    h.insert(HOST, HeaderValue::from_static("accounts.mts241.sch.id"));
    h.insert(
        ORIGIN,
        HeaderValue::from_static("https://accounts.mts241.sch.id"),
    );
    assert!(prod.check(&h).is_ok());

    h.insert(
        ORIGIN,
        HeaderValue::from_static("http://accounts.mts241.sch.id"),
    );
    assert!(prod.check(&h).is_err());
    h.remove(ORIGIN);
    assert!(prod.check(&h).is_err());
}

#[test]
fn same_origin_allows_dev_sso_apps_proxy() -> TestResult {
    let dev = SameOriginChecker::new(
        false,
        vec!["http://localhost:5173".to_owned()],
        "http://localhost:5180".to_owned(),
        vec![
            "http://localhost:5183".to_owned(),
            "http://localhost:5184".to_owned(),
            "http://localhost:5185".to_owned(),
        ],
    );
    for allowed_origin in [
        "http://localhost:3000",
        "http://localhost:5173",
        "http://localhost:5180",
        "http://localhost:5183",
        "http://localhost:5184",
        "http://localhost:5185",
    ] {
        let mut dev_h = HeaderMap::new();
        dev_h.insert(HOST, HeaderValue::from_static("localhost:3000"));
        dev_h.insert(ORIGIN, HeaderValue::from_str(allowed_origin)?);
        assert!(
            dev.check(&dev_h).is_ok(),
            "expected {allowed_origin} allowed"
        );
    }
    let mut evil = HeaderMap::new();
    evil.insert(HOST, HeaderValue::from_static("localhost:3000"));
    evil.insert(ORIGIN, HeaderValue::from_static("http://evil.example"));
    assert!(dev.check(&evil).is_err());
    Ok(())
}

#[tokio::test]
async fn rate_limiter_enforces_auth_subject_bucket_and_429_envelope() -> TestResult {
    let limiter = RateLimiter::new(Duration::from_mins(1), 500, Duration::from_mins(1), 20, 1);
    let mut headers = HeaderMap::new();
    headers.insert(
        "x-forwarded-for",
        HeaderValue::from_static("203.0.113.10, 10.0.0.1"),
    );
    let peer = Some(IpAddr::V4(Ipv4Addr::LOCALHOST));

    for _ in 0..20 {
        assert!(limiter.check_auth(&headers, peer, Some("user-a")).is_ok());
    }
    let blocked = limiter
        .check_auth(&headers, peer, Some("user-a"))
        .err()
        .ok_or("expected 429 response")?;
    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(blocked.headers().contains_key("retry-after"));
    let raw = to_bytes(blocked.into_body(), usize::MAX).await?;
    let json: Value = serde_json::from_slice(&raw)?;
    assert_eq!(json["statusCode"], 429);
    assert_eq!(json["code"], "TOO_MANY_REQUESTS");
    assert!(json["data"].is_null());

    assert!(limiter.check_auth(&headers, peer, Some("user-b")).is_ok());
    assert_eq!(auth_secret_subject("secret-token").len(), 32);
    Ok(())
}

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

#[test]
fn s3_presign_matches_sigv4_query_signature_and_upload_validates_avif() -> TestResult {
    let ts: Timestamp = "2013-05-24T00:00:00Z".parse()?;
    let url = presign_get_url(
        "https://examplebucket.s3.amazonaws.com",
        "us-east-1",
        "",
        "AKIAIOSFODNN7EXAMPLE",
        "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
        "test.txt",
        86_400,
        ts,
    )?;
    assert!(url.contains("X-Amz-Algorithm=AWS4-HMAC-SHA256"));
    assert!(url.contains(
        "X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
    ));

    let path_url = presign_get_url(
        "http://127.0.0.1:9000",
        "ap-southeast-1",
        "mts241",
        "ak",
        "sk",
        "profiles/avatars/u1/a.avif",
        3600,
        ts,
    )?;
    assert!(path_url.starts_with("http://127.0.0.1:9000/mts241/profiles/avatars/u1/a.avif?"));
    assert!(path_url.contains("X-Amz-Signature="));

    let avif = b"\x00\x00\x00\x1cftypavif\x00\x00\x00\x00mif1avif".to_vec();
    let validated_avif = validate_avatar_upload("me.avif", avif)?;
    assert_eq!(validated_avif.mime_type, "image/avif");
    assert_eq!(validated_avif.extension, "avif");
    assert_eq!(
        validated_avif.sha256,
        sha256_bytes_hex(&validated_avif.bytes)
    );

    let jpeg = validate_avatar_upload("p.jpg", vec![0xFF, 0xD8, 0xFF, 0xE0])?;
    assert_eq!(jpeg.mime_type, "image/jpeg");
    assert!(validate_avatar_upload("doc.pdf", b"%PDF-1.7\n".to_vec()).is_err());
    assert!(validate_avatar_upload("xss.jpg", b"<html></html>".to_vec()).is_err());
    let mut big = vec![0xFF, 0xD8, 0xFF];
    big.resize(MAX_AVATAR_BYTES + 1, 0);
    assert!(validate_avatar_upload("big.jpg", big).is_err());
    Ok(())
}
