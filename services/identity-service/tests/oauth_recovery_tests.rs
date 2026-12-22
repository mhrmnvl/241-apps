use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{CONTENT_TYPE, LOCATION, SET_COOKIE};
use axum::http::{Method, Request, StatusCode};
use identity_service::catalog;
use identity_service::config::{GoogleOAuthConfig, IdentityConfig};
use identity_service::modules::auth;
use identity_service::modules::auth::oauth_redirect::{
    OAuthIntent, OAuthRealm, encode_oauth_state,
};
use identity_service::platform::google_oauth::{GoogleOAuthPort, HttpGoogleOAuthClient};
use identity_service::platform::resend_email::{EmailSenderPort, ResendEmailClient};
use identity_service::shared::identity_port::LocalIdentityPort;
use identity_service::shared::jwt::JwtManager;
use identity_service::state::IdentityState;
use jiff::{SignedDuration, Timestamp};
use jiff_sqlx::ToSqlx;
use platform_core::identity::IdentityPort;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_string_contains, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn oauth_env_map() -> HashMap<String, String> {
    HashMap::from([
        (
            "DATABASE_URL".to_owned(),
            "postgresql://mts241:mts241@127.0.0.1:5433/postgres".to_owned(),
        ),
        ("NODE_ENV".to_owned(), "development".to_owned()),
        (
            "JWT_SECRET".to_owned(),
            "test-jwt-secret-key-at-least-32-bytes".to_owned(),
        ),
        (
            "PROVISIONING_SERVICE_TOKEN".to_owned(),
            "test-provisioning-token-32-chars!!".to_owned(),
        ),
        (
            "SSO_ACCOUNTS_ORIGIN".to_owned(),
            "http://localhost:5180".to_owned(),
        ),
        (
            "SSO_APPS".to_owned(),
            "account=http://localhost:5180/oauth/callback".to_owned(),
        ),
        ("GOOGLE_CLIENT_ID".to_owned(), "cid".to_owned()),
        ("GOOGLE_CLIENT_SECRET".to_owned(), "csec".to_owned()),
        (
            "GOOGLE_CALLBACK_URL".to_owned(),
            "http://localhost:3000/auth/google/callback".to_owned(),
        ),
        (
            "GOOGLE_OAUTH_SUCCESS_REDIRECT_URL".to_owned(),
            "http://localhost:5186/oauth/callback".to_owned(),
        ),
        (
            "GOOGLE_OAUTH_REDIRECT_ALLOWLIST".to_owned(),
            "http://localhost:5186".to_owned(),
        ),
        ("GOOGLE_SIGNUP_ENABLED".to_owned(), "true".to_owned()),
    ])
}

async fn mock_oauth_and_resend() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/emails"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "em_1" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "access_token": "gtok" })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/userinfo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "sub": "g-new-applicant",
            "email": "baru@mts241.sch.id",
            "email_verified": true
        })))
        .mount(&server)
        .await;
    server
}

fn wired_oauth_app(
    pool: PgPool,
    server: &MockServer,
    env: &HashMap<String, String>,
) -> Result<(Router, IdentityState), Box<dyn std::error::Error>> {
    let cfg = IdentityConfig::from_map(env)?;
    let gcfg = cfg.google_oauth.clone().ok_or("missing google cfg")?;
    let gclient = HttpGoogleOAuthClient::new(reqwest::Client::new(), gcfg).with_endpoints(
        format!("{}/auth", server.uri()),
        format!("{}/token", server.uri()),
        format!("{}/userinfo", server.uri()),
    );
    let rclient = ResendEmailClient::new(
        reqwest::Client::new(),
        Some("re_test".to_owned()),
        "noreply@mts241.sch.id".to_owned(),
        false,
    )
    .with_base_url(&server.uri());
    let state = IdentityState::from_config(pool, cfg, reqwest::Client::new())
        .with_google_oauth(Some(Arc::new(gclient)))
        .with_email_sender(Arc::new(rclient));
    Ok((auth::router().with_state(state.clone()), state))
}

#[tokio::test]
async fn google_oauth_exchanges_code_and_reads_userinfo() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("grant_type=authorization_code"))
        .and(body_string_contains("code=auth-code-123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "access_token": "gx" })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/userinfo"))
        .and(header("authorization", "Bearer gx"))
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
    assert!(
        client
            .authorize_url(Some("st123"), None)?
            .contains("state=st123")
    );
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

    let dev = ResendEmailClient::new(reqwest::Client::new(), None, "a@b.c".to_owned(), false);
    assert!(
        dev.send_email("u@mts241.sch.id", "Reset", "<p>Hi</p>")
            .await
    );
    let prod = ResendEmailClient::new(reqwest::Client::new(), None, "a@b.c".to_owned(), true);
    assert!(
        !prod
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
    let (user_id, parent_id, child_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    sqlx::query("INSERT INTO users (id, username, is_active) VALUES ($1, 'guru.test', true)")
        .bind(user_id)
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE code = 'LIBRARIAN'")
        .bind(user_id).execute(&pool).await?;
    let exp = (Timestamp::now() + SignedDuration::from_hours(24)).to_sqlx();
    sqlx::query("INSERT INTO auth_sessions (id, user_id, token_hash, expires_at, absolute_expires_at) VALUES ($1, $2, 'h1', $3, $3)")
        .bind(parent_id).bind(user_id).bind(exp).execute(&pool).await?;
    sqlx::query("INSERT INTO auth_sessions (id, user_id, token_hash, expires_at, absolute_expires_at, parent_session_id, app_key) VALUES ($1, $2, 'h2', $3, $3, $4, 'library')")
        .bind(child_id).bind(user_id).bind(exp).bind(parent_id).execute(&pool).await?;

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
    let resolved = port.resolve(&token).await?.ok_or("expected identity")?;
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

#[sqlx::test(migrations = "./migrations")]
async fn forgot_and_reset_password_flow(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let server = mock_oauth_and_resend().await;
    let (app, state) = wired_oauth_app(pool.clone(), &server, &oauth_env_map())?;
    let hash = state.password.hash("BeforeReset123!").await?;
    sqlx::query("WITH account AS (INSERT INTO users (id, username, password_hash, is_active) VALUES ($1, 'account-one', $2, true) RETURNING id) INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date, email) SELECT id, 'Sample', '01', 'MALE', 'Bandung', '2000-01-01', 'reset@mts241.sch.id' FROM account")
        .bind(Uuid::new_v4()).bind(&hash).execute(&pool).await?;

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/auth/forgot-password")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "login": "reset@mts241.sch.id" }).to_string(),
                ))?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: Value = serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await?)?;
    let debug_token = body["data"]["debugToken"].as_str().ok_or("no debugToken")?;

    let reset_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/auth/reset-password")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "token": debug_token, "newPassword": "AfterReset123!" }).to_string(),
                ))?,
        )
        .await?;
    assert_eq!(reset_resp.status(), StatusCode::OK);

    let replay_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/auth/reset-password")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "token": debug_token, "newPassword": "Another123!" }).to_string(),
                ))?,
        )
        .await?;
    assert_eq!(replay_resp.status(), StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn google_oauth_signup_callback_and_unconfigured_503(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let server = mock_oauth_and_resend().await;
    let mut env = oauth_env_map();
    let (app, _) = wired_oauth_app(pool.clone(), &server, &env)?;

    let st = encode_oauth_state(
        "http://localhost:5186",
        OAuthIntent::Signup,
        OAuthRealm::Applicant,
    );
    let cb = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/auth/google/callback?code=c1&state={st}"))
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(cb.status(), StatusCode::FOUND);
    let loc = cb
        .headers()
        .get(LOCATION)
        .and_then(|v| v.to_str().ok())
        .ok_or("no loc")?;
    assert!(loc.contains("oauthOutcome=signup-created"));
    assert!(cb.headers().contains_key(SET_COOKIE));

    env.remove("GOOGLE_CLIENT_ID");
    let uncfg = IdentityState::from_config(
        pool,
        IdentityConfig::from_map(&env)?,
        reqwest::Client::new(),
    );
    let resp = auth::router()
        .with_state(uncfg)
        .oneshot(Request::builder().uri("/auth/google").body(Body::empty())?)
        .await?;
    assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn reset_password_is_atomic_revokes_sessions_and_rejects_concurrent_replay(
    pool: PgPool,
) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let server = mock_oauth_and_resend().await;
    let (app, state) = wired_oauth_app(pool.clone(), &server, &oauth_env_map())?;
    let uid = Uuid::new_v4();
    let hash = state.password.hash("BeforeReset123!").await?;
    sqlx::query("WITH account AS (INSERT INTO users (id, username, password_hash, is_active) VALUES ($1, 'account-two', $2, true) RETURNING id) INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date, email) SELECT id, 'Sample', '01', 'MALE', 'Bandung', '2000-01-01', 'race@mts241.sch.id' FROM account")
        .bind(uid).bind(&hash).execute(&pool).await?;
    let exp = (Timestamp::now() + SignedDuration::from_hours(24)).to_sqlx();
    sqlx::query("INSERT INTO auth_sessions (user_id, token_hash, expires_at, absolute_expires_at) VALUES ($1, 'active-sess', $2, $2)")
        .bind(uid).bind(exp).execute(&pool).await?;

    let fresp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/auth/forgot-password")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "login": "race@mts241.sch.id" }).to_string(),
                ))?,
        )
        .await?;
    let fbody: Value = serde_json::from_slice(&to_bytes(fresp.into_body(), usize::MAX).await?)?;
    let token = fbody["data"]["debugToken"]
        .as_str()
        .ok_or("no debugToken")?
        .to_owned();

    let payload = json!({ "token": token, "newPassword": "AfterRaceReset123!" }).to_string();
    let r1 = app.clone().oneshot(
        Request::builder()
            .method(Method::POST)
            .uri("/auth/reset-password")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(payload.clone()))?,
    );
    let r2 = app.clone().oneshot(
        Request::builder()
            .method(Method::POST)
            .uri("/auth/reset-password")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(payload))?,
    );
    let (res1, res2) = tokio::join!(r1, r2);
    let mut codes = [res1?.status().as_u16(), res2?.status().as_u16()];
    codes.sort_unstable();
    assert_eq!(codes, [200, 400]);

    let active: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM auth_sessions WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(uid)
    .fetch_one(&pool)
    .await?;
    assert_eq!(active, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn google_oauth_signin_and_sso_never_create_orphan_users(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let server = mock_oauth_and_resend().await;

    let mut env_disabled = oauth_env_map();
    env_disabled.insert("GOOGLE_SIGNUP_ENABLED".to_owned(), "false".to_owned());
    let (app_disabled, _) = wired_oauth_app(pool.clone(), &server, &env_disabled)?;
    let st_signin = encode_oauth_state(
        "http://localhost:5186",
        OAuthIntent::Signin,
        OAuthRealm::Applicant,
    );
    let cb1 = app_disabled
        .oneshot(
            Request::builder()
                .uri(format!("/auth/google/callback?code=c1&state={st_signin}"))
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(cb1.status(), StatusCode::FOUND);
    assert!(!cb1.headers().contains_key(SET_COOKIE));
    let loc1 = cb1
        .headers()
        .get(LOCATION)
        .and_then(|v| v.to_str().ok())
        .ok_or("no loc1")?;
    assert!(loc1.contains("signup=1"));

    let (app_enabled, _) = wired_oauth_app(pool.clone(), &server, &oauth_env_map())?;
    let st_sso = encode_oauth_state(
        "http://localhost:5180",
        OAuthIntent::Signin,
        OAuthRealm::Sso,
    );
    let cb2 = app_enabled
        .oneshot(
            Request::builder()
                .uri(format!("/auth/google/callback?code=c2&state={st_sso}"))
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(cb2.status(), StatusCode::FOUND);
    assert!(!cb2.headers().contains_key(SET_COOKIE));
    let loc2 = cb2
        .headers()
        .get(LOCATION)
        .and_then(|v| v.to_str().ok())
        .ok_or("no loc2")?;
    assert!(loc2.contains("/login?error=google"));

    let users_cnt: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE username = 'baru@mts241.sch.id'")
            .fetch_one(&pool)
            .await?;
    let oauth_cnt: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM oauth_accounts")
        .fetch_one(&pool)
        .await?;
    assert_eq!(users_cnt, 0);
    assert_eq!(oauth_cnt, 0);
    Ok(())
}
