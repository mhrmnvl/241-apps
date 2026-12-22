use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{LOCATION, SET_COOKIE};
use axum::http::{Request, StatusCode};
use identity_service::config::IdentityConfig;
use identity_service::modules::auth;
use identity_service::modules::auth::oauth_redirect::{
    OAuthIntent, OAuthRealm, encode_oauth_state,
};
use identity_service::platform::google_oauth::HttpGoogleOAuthClient;
use identity_service::state::IdentityState;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type Error = Box<dyn std::error::Error>;
type TestResult = Result<(), Error>;
const DOMAIN: &str = "mts241alikhlash.sch.id";

fn google_app(pool: PgPool, server: &MockServer, restricted: bool) -> Result<Router, Error> {
    let mut env = HashMap::from([
        (
            "DATABASE_URL".into(),
            "postgresql://localhost/identity".into(),
        ),
        ("JWT_SECRET".into(), "a1b2c3d4".repeat(8)),
        ("PROVISIONING_SERVICE_TOKEN".into(), "9e8f7a6b".repeat(8)),
        ("SSO_ACCOUNTS_ORIGIN".into(), "http://localhost:5180".into()),
        (
            "SSO_APPS".into(),
            "account=http://localhost:5180/oauth/callback".into(),
        ),
        ("GOOGLE_CLIENT_ID".into(), "fixture".into()),
        ("GOOGLE_CLIENT_SECRET".into(), "x".repeat(40)),
        (
            "GOOGLE_CALLBACK_URL".into(),
            "http://localhost:3000/auth/google/callback".into(),
        ),
        (
            "GOOGLE_OAUTH_SUCCESS_REDIRECT_URL".into(),
            "http://localhost:5186/oauth/callback".into(),
        ),
        ("GOOGLE_SIGNUP_ENABLED".into(), "true".into()),
    ]);
    if restricted {
        env.insert("GOOGLE_HOSTED_DOMAIN".into(), DOMAIN.into());
    }
    let cfg = IdentityConfig::from_map(&env)?;
    let client = HttpGoogleOAuthClient::new(
        reqwest::Client::new(),
        cfg.google_oauth.clone().ok_or("missing Google config")?,
    )
    .with_endpoints(
        format!("{}/auth", server.uri()),
        format!("{}/token", server.uri()),
        format!("{}/userinfo", server.uri()),
    );
    let state = IdentityState::from_config(pool, cfg, reqwest::Client::new())
        .with_google_oauth(Some(Arc::new(client)));
    Ok(auth::router().with_state(state))
}

async fn provider(domain: Option<&str>) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"access_token":"fixture"})))
        .mount(&server)
        .await;
    let mut info =
        json!({"sub":"sample-google-id", "email":format!("user@{DOMAIN}"), "email_verified":true});
    if let Some(domain) = domain {
        info["hd"] = json!(domain);
    }
    Mock::given(method("GET"))
        .and(path("/userinfo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(info))
        .mount(&server)
        .await;
    server
}

#[sqlx::test(migrations = "./migrations")]
async fn domain_hint_is_optional_and_matching_claim_signs_in(pool: PgPool) -> TestResult {
    for restricted in [false, true] {
        let server = provider(restricted.then_some(DOMAIN)).await;
        let app = google_app(pool.clone(), &server, restricted)?;
        let start = app
            .clone()
            .oneshot(Request::get("/auth/google").body(Body::empty())?)
            .await?;
        let url = reqwest::Url::parse(start.headers()[LOCATION].to_str()?)?;
        let hd = url
            .query_pairs()
            .find(|(k, _)| k == "hd")
            .map(|(_, v)| v.into_owned());
        assert_eq!(hd.as_deref(), restricted.then_some(DOMAIN));
        let response = app
            .oneshot(Request::get("/auth/google/callback?code=fixture").body(Body::empty())?)
            .await?;
        assert_eq!(response.status(), StatusCode::FOUND);
        assert!(response.headers().contains_key(SET_COOKIE));
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn wrong_or_missing_claim_is_rejected_before_linking_or_issuing_sessions(
    pool: PgPool,
) -> TestResult {
    for domain in [Some("gmail.com"), None] {
        let server = provider(domain).await;
        let app = google_app(pool.clone(), &server, true)?;
        for realm in [OAuthRealm::Applicant, OAuthRealm::Sso] {
            let state = encode_oauth_state("http://localhost:5180", OAuthIntent::Signin, realm);
            let response = app
                .clone()
                .oneshot(
                    Request::get(format!("/auth/google/callback?code=fixture&state={state}"))
                        .body(Body::empty())?,
                )
                .await?;
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
            assert!(!response.headers().contains_key(SET_COOKIE));
            let body: Value = serde_json::from_slice(&to_bytes(response.into_body(), 4096).await?)?;
            assert_eq!(body["code"], "GOOGLE_DOMAIN_NOT_ALLOWED");
            assert_eq!(body["message"], "Gunakan akun Google sekolah.");
        }
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&pool)
        .await?;
    assert_eq!(count, 0);
    Ok(())
}
