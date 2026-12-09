use std::sync::Arc;
use std::time::Duration;

use axum::body::to_bytes;
use axum::http::{Request, StatusCode};
use axum::response::IntoResponse;
use chrono::{NaiveDate, TimeZone, Utc};
use chrono_tz::Asia::Jakarta;
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::audit_log::{
    AuditLogClient, AuditLogEntry, HttpAuditLogClient, safe_write_audit,
};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig, IdentityPort};
use platform_core::provisioning::verify_provisioning_token;
use platform_core::response::{ApiResponse, PaginatedResponse};
use platform_core::time::jakarta_date;
use serde_json::{Value, json};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn jakarta_date_respects_utc_midnight_boundaries() -> TestResult {
    let before_midnight_wib = Utc
        .with_ymd_and_hms(2026, 12, 8, 16, 59, 59)
        .single()
        .ok_or("invalid timestamp")?;
    let after_midnight_wib = Utc
        .with_ymd_and_hms(2026, 12, 8, 17, 0, 0)
        .single()
        .ok_or("invalid timestamp")?;
    let late_utc = Utc
        .with_ymd_and_hms(2026, 12, 8, 23, 45, 0)
        .single()
        .ok_or("invalid timestamp")?;

    assert_eq!(
        jakarta_date(before_midnight_wib, Jakarta),
        NaiveDate::from_ymd_opt(2026, 12, 8).ok_or("bad date")?
    );
    assert_eq!(
        jakarta_date(after_midnight_wib, Jakarta),
        NaiveDate::from_ymd_opt(2026, 12, 9).ok_or("bad date")?
    );
    assert_eq!(
        jakarta_date(late_utc, Jakarta),
        NaiveDate::from_ymd_opt(2026, 12, 9).ok_or("bad date")?
    );
    Ok(())
}

#[tokio::test]
async fn identity_client_coalesces_concurrent_requests_and_caches() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(header("x-provisioning-token", "prov-secret"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(60))
                .set_body_json(json!({
                    "data": {
                        "active": true,
                        "userId": "11111111-1111-1111-1111-111111111111",
                        "identifier": "librarian@mts241",
                        "sessionId": "sess-1",
                        "roles": ["LIBRARIAN"],
                        "permissions": ["library-catalog.read"]
                    }
                })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = Arc::new(HttpIdentityClient::new(
        reqwest::Client::new(),
        &server.uri(),
        "prov-secret".to_owned(),
        IdentityCacheConfig {
            ttl: Duration::from_secs(30),
            timeout: Duration::from_secs(3),
            max_entries: 100,
            max_concurrent: 100,
        },
    ));

    let mut handles = Vec::new();
    for _ in 0..20 {
        let c = Arc::clone(&client);
        handles.push(tokio::spawn(
            async move { c.resolve("same-jwt-token").await },
        ));
    }
    for handle in handles {
        let identity = handle.await??.ok_or("expected active identity")?;
        assert_eq!(identity.user_id, "11111111-1111-1111-1111-111111111111");
        assert_eq!(identity.permissions, vec!["library-catalog.read"]);
    }
    Ok(())
}

#[tokio::test]
async fn identity_client_returns_none_for_inactive_and_503_on_outage() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "active": false }
        })))
        .mount(&server)
        .await;

    let client = HttpIdentityClient::new(
        reqwest::Client::new(),
        &server.uri(),
        "prov-secret".to_owned(),
        IdentityCacheConfig::default(),
    );
    assert!(client.resolve("revoked-token").await?.is_none());

    let down_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&down_server)
        .await;

    let down_client = HttpIdentityClient::new(
        reqwest::Client::new(),
        &down_server.uri(),
        "prov-secret".to_owned(),
        IdentityCacheConfig::default(),
    );
    let err = down_client
        .resolve("any-token")
        .await
        .err()
        .ok_or("expected 503 error")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[test]
fn access_control_enforces_permissions_and_single_super_admin_bypass() -> TestResult {
    let staff = AuthenticatedUser {
        user_id: "u1".to_owned(),
        identifier: "staff".to_owned(),
        session_id: "s1".to_owned(),
        roles: vec!["LIBRARIAN".to_owned()],
        permissions: vec!["library-catalog.read".to_owned()],
    };
    assert!(assert_permissions(&staff, &["library-catalog.read"]).is_ok());
    let forbidden = assert_permissions(&staff, &["library-catalog.manage"])
        .err()
        .ok_or("expected forbidden")?;
    assert_eq!(forbidden.status_code(), StatusCode::FORBIDDEN);
    assert!(
        assert_any_permission(&staff, &["library-catalog.manage", "library-catalog.read"]).is_ok()
    );

    let super_admin = AuthenticatedUser {
        user_id: "u0".to_owned(),
        identifier: "root".to_owned(),
        session_id: "s0".to_owned(),
        roles: vec!["SUPER_ADMIN".to_owned()],
        permissions: vec![],
    };
    assert!(assert_permissions(&super_admin, &["library-catalog.manage"]).is_ok());
    Ok(())
}

#[test]
fn provisioning_token_verification_checks_exact_secret() -> TestResult {
    let mut req = Request::builder().uri("/internal").body(())?;
    assert!(verify_provisioning_token(req.headers(), "secret-123").is_err());

    req.headers_mut()
        .insert("x-provisioning-token", "wrong-secret".parse()?);
    assert!(verify_provisioning_token(req.headers(), "secret-123").is_err());

    req.headers_mut()
        .insert("x-provisioning-token", "short".parse()?);
    assert!(verify_provisioning_token(req.headers(), "secret-123").is_err());

    req.headers_mut()
        .insert("x-provisioning-token", "secret-123-extra".parse()?);
    assert!(verify_provisioning_token(req.headers(), "secret-123").is_err());

    req.headers_mut()
        .insert("x-provisioning-token", "secret-123".parse()?);
    assert!(verify_provisioning_token(req.headers(), "secret-123").is_ok());
    Ok(())
}

#[tokio::test]
async fn safe_write_audit_logs_and_does_not_fail_when_identity_is_down() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;

    let client = HttpAuditLogClient::new(
        reqwest::Client::new(),
        &server.uri(),
        "prov-secret".to_owned(),
        Duration::from_secs(3),
    );
    let entry = AuditLogEntry {
        user_id: Some("u1".to_owned()),
        action: "library.loan.created".to_owned(),
        resource: "book_loan".to_owned(),
        resource_id: Some("l1".to_owned()),
        metadata: Some(json!({ "copyCode": "BK-001" })),
        ip_address: None,
        user_agent: None,
    };

    let err = client
        .create(entry.clone())
        .await
        .err()
        .ok_or("expected error")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);

    let server2 = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(503))
        .expect(1)
        .mount(&server2)
        .await;
    let client2 = HttpAuditLogClient::new(
        reqwest::Client::new(),
        &server2.uri(),
        "prov-secret".to_owned(),
        Duration::from_secs(3),
    );
    safe_write_audit(&client2, entry).await;
    Ok(())
}

#[tokio::test]
async fn envelopes_match_241_apps_wire_format() -> TestResult {
    let ok_resp = ApiResponse::ok(json!({ "id": "1" })).into_response();
    assert_eq!(ok_resp.status(), StatusCode::OK);
    let ok_json: Value = serde_json::from_slice(&to_bytes(ok_resp.into_body(), 8192).await?)?;
    assert_eq!(ok_json["statusCode"], 200);
    assert_eq!(ok_json["message"], "Success");
    assert_eq!(ok_json["data"]["id"], "1");

    let page_resp = PaginatedResponse::new(vec![json!({"id": "1"})], 10, 1, 20).into_response();
    let page_json: Value = serde_json::from_slice(&to_bytes(page_resp.into_body(), 8192).await?)?;
    assert_eq!(page_json["meta"]["total"], 10);
    assert_eq!(page_json["meta"]["page"], 1);
    assert_eq!(page_json["meta"]["limit"], 20);

    let conflict =
        AppError::conflict("COPY_NOT_AVAILABLE", "Eksemplar sedang dipinjam").into_response();
    assert_eq!(conflict.status(), StatusCode::CONFLICT);
    let conflict_json: Value =
        serde_json::from_slice(&to_bytes(conflict.into_body(), 8192).await?)?;
    assert_eq!(conflict_json["statusCode"], 409);
    assert_eq!(conflict_json["code"], "COPY_NOT_AVAILABLE");
    assert!(conflict_json["data"].is_null());

    let internal = AppError::internal("secret db password leaked").into_response();
    assert_eq!(internal.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let internal_json: Value =
        serde_json::from_slice(&to_bytes(internal.into_body(), 8192).await?)?;
    assert_eq!(internal_json["message"], "Internal server error");
    assert!(!internal_json.to_string().contains("secret db password"));
    Ok(())
}

#[tokio::test]
async fn identity_client_recovers_when_first_caller_is_cancelled_mid_flight() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(80))
                .set_body_json(json!({
                    "data": {
                        "active": true,
                        "userId": "22222222-2222-2222-2222-222222222222",
                        "identifier": "user@mts241",
                        "sessionId": "sess-2",
                        "roles": [],
                        "permissions": ["library-catalog.read"]
                    }
                })),
        )
        .mount(&server)
        .await;

    let client = Arc::new(HttpIdentityClient::new(
        reqwest::Client::new(),
        &server.uri(),
        "prov-secret".to_owned(),
        IdentityCacheConfig::default(),
    ));

    let first = Arc::clone(&client);
    let first_task = tokio::spawn(async move { first.resolve("cancel-token").await });
    tokio::time::sleep(Duration::from_millis(15)).await;
    first_task.abort();
    let _ = first_task.await;

    let second = tokio::time::timeout(Duration::from_millis(400), client.resolve("cancel-token"))
        .await
        .map_err(|_| "second caller hung on leaked in_flight slot")??
        .ok_or("expected identity")?;
    assert_eq!(second.user_id, "22222222-2222-2222-2222-222222222222");
    Ok(())
}

#[tokio::test]
async fn identity_client_evicts_oldest_expiring_entry_when_full() -> TestResult {
    let server = MockServer::start().await;
    for (tok, expected_calls) in [("tok-1", 2), ("tok-2", 1), ("tok-3", 1)] {
        Mock::given(method("POST"))
            .and(path("/auth/introspect"))
            .and(wiremock::matchers::body_partial_json(
                json!({ "token": tok }),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "active": true,
                    "userId": "33333333-3333-3333-3333-333333333333",
                    "identifier": tok,
                    "sessionId": "sess-evict",
                    "roles": [],
                    "permissions": []
                }
            })))
            .expect(expected_calls)
            .mount(&server)
            .await;
    }

    let client = HttpIdentityClient::new(
        reqwest::Client::new(),
        &server.uri(),
        "prov-secret".to_owned(),
        IdentityCacheConfig {
            ttl: Duration::from_secs(30),
            timeout: Duration::from_secs(3),
            max_entries: 2,
            max_concurrent: 10,
        },
    );

    assert!(client.resolve("tok-1").await?.is_some());
    tokio::time::sleep(Duration::from_millis(15)).await;
    assert!(client.resolve("tok-2").await?.is_some());
    tokio::time::sleep(Duration::from_millis(15)).await;
    assert!(client.resolve("tok-3").await?.is_some());
    assert!(client.resolve("tok-2").await?.is_some());
    assert!(client.resolve("tok-3").await?.is_some());
    assert!(client.resolve("tok-1").await?.is_some());
    Ok(())
}
