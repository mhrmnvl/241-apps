use std::time::Duration;

use chrono::{Duration as ChronoDuration, Utc};
use identity_service::catalog;
use identity_service::config::GoogleOAuthConfig;
use identity_service::platform::google_oauth::{GoogleOAuthPort, HttpGoogleOAuthClient};
use identity_service::platform::resend_email::{EmailSenderPort, ResendEmailClient};
use identity_service::shared::identity_port::LocalIdentityPort;
use identity_service::shared::jwt::JwtManager;
use platform_core::identity::IdentityPort;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{body_string_contains, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn google_oauth_exchanges_code_and_reads_userinfo() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("grant_type=authorization_code"))
        .and(body_string_contains("code=auth-code-123"))
        .and(body_string_contains("client_id=cid"))
        .and(body_string_contains("client_secret=csec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "goog-access-xyz"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/userinfo"))
        .and(header("authorization", "Bearer goog-access-xyz"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "sub": "google-sub-42",
            "email": "guru@mts241.sch.id",
            "email_verified": true
        })))
        .mount(&server)
        .await;

    let cfg = GoogleOAuthConfig {
        client_id: "cid".to_owned(),
        client_secret: "csec".to_owned(),
        callback_url: "http://localhost:3000/auth/google/callback".to_owned(),
        success_redirect_url: "http://localhost:5180/oauth/callback".to_owned(),
        redirect_allowlist: vec!["http://localhost:5180".to_owned()],
        signup_enabled: false,
    };
    let client = HttpGoogleOAuthClient::new(reqwest::Client::new(), cfg).with_endpoints(
        format!("{}/auth", server.uri()),
        format!("{}/token", server.uri()),
        format!("{}/userinfo", server.uri()),
    );

    let auth_url = client.authorize_url(Some("st123"), None)?;
    assert!(auth_url.contains("client_id=cid"));
    assert!(auth_url.contains("state=st123"));

    let info = client.exchange_code("auth-code-123", None).await?;
    assert_eq!(info.provider_user_id, "google-sub-42");
    assert_eq!(info.email, "guru@mts241.sch.id");
    assert!(info.email_verified);
    Ok(())
}

#[tokio::test]
async fn resend_email_sends_bearer_payload_and_degrades_gracefully_without_key() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/emails"))
        .and(header("authorization", "Bearer re_live_key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "em_1" })))
        .mount(&server)
        .await;

    let active = ResendEmailClient::new(
        reqwest::Client::new(),
        Some("re_live_key".to_owned()),
        "noreply@mts241.sch.id".to_owned(),
        true,
    )
    .with_base_url(&server.uri());
    assert!(
        active
            .send_email("u@mts241.sch.id", "Reset", "<p>Hi</p>")
            .await
    );

    let dev_no_key = ResendEmailClient::new(
        reqwest::Client::new(),
        None,
        "onboarding@resend.dev".to_owned(),
        false,
    );
    assert!(
        dev_no_key
            .send_email("u@mts241.sch.id", "Reset", "<p>Hi</p>")
            .await
    );

    let prod_no_key = ResendEmailClient::new(
        reqwest::Client::new(),
        None,
        "onboarding@resend.dev".to_owned(),
        true,
    );
    assert!(
        !prod_no_key
            .send_email("u@mts241.sch.id", "Reset", "<p>Hi</p>")
            .await
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn local_identity_port_resolves_active_session_and_rejects_revoked_parent(
    pool: PgPool,
) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let user_id = Uuid::new_v4();
    let parent_id = Uuid::new_v4();
    let child_id = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, identifier, is_active) VALUES ($1, 'guru.test', true)")
        .bind(user_id)
        .execute(&pool)
        .await?;
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE code = 'LIBRARIAN'",
    )
    .bind(user_id)
    .execute(&pool)
    .await?;

    let exp = Utc::now() + ChronoDuration::hours(24);
    sqlx::query(
        "INSERT INTO auth_sessions (id, user_id, token_hash, expires_at, absolute_expires_at) VALUES ($1, $2, 'h1', $3, $3)",
    )
    .bind(parent_id)
    .bind(user_id)
    .bind(exp)
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO auth_sessions (id, user_id, token_hash, expires_at, absolute_expires_at, parent_session_id, app_key) VALUES ($1, $2, 'h2', $3, $3, $4, 'library')",
    )
    .bind(child_id)
    .bind(user_id)
    .bind(exp)
    .bind(parent_id)
    .execute(&pool)
    .await?;

    let jwt = JwtManager::new(
        "local-port-test-secret-at-least-32-chars".to_owned(),
        Duration::from_mins(15),
        Duration::from_hours(168),
        Duration::from_hours(720),
    );
    let port = LocalIdentityPort::new(pool.clone(), jwt.clone());
    let token = jwt.sign_access(
        &user_id.to_string(),
        &child_id.to_string(),
        "guru.test",
        &[],
        &[],
    )?;

    let resolved = port
        .resolve(&token)
        .await?
        .ok_or("expected active identity")?;
    assert_eq!(resolved.user_id, user_id.to_string());
    assert_eq!(resolved.identifier, "guru.test");
    assert!(resolved.roles.contains(&"LIBRARIAN".to_owned()));
    assert!(
        resolved
            .permissions
            .contains(&"library-catalog.read".to_owned())
    );

    sqlx::query("UPDATE auth_sessions SET revoked_at = now() WHERE id = $1")
        .bind(parent_id)
        .execute(&pool)
        .await?;
    assert!(port.resolve(&token).await?.is_none());
    Ok(())
}
