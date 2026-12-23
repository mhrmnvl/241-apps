use std::collections::HashMap;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use identity_service::app::build_router;
use identity_service::config::IdentityConfig;
use identity_service::state::IdentityState;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

type Error = Box<dyn std::error::Error>;

fn app(limit: u32, auth_limit: u32) -> Result<Router, Error> {
    let env: HashMap<_, _> = [
        ("DATABASE_URL", "postgresql://localhost/identity".to_owned()),
        ("JWT_SECRET", "a1b2c3d4".repeat(8)),
        ("PROVISIONING_SERVICE_TOKEN", "d4c3b2a1".repeat(8)),
        ("SSO_ACCOUNTS_ORIGIN", "http://localhost:5173".to_owned()),
        (
            "SSO_APPS",
            "account=http://localhost:5173/auth/callback".to_owned(),
        ),
        ("TRUST_PROXY", "1".to_owned()),
        ("THROTTLE_LIMIT", limit.to_string()),
        ("AUTH_THROTTLE_LIMIT", auth_limit.to_string()),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value))
    .collect();
    let pool = PgPoolOptions::new().connect_lazy("postgresql://localhost/identity")?;
    let config = IdentityConfig::from_map(&env)?;
    Ok(build_router(IdentityState::from_config(
        pool,
        config,
        reqwest::Client::new(),
    )))
}

async fn limited(app: &Router, method: &str, path: &str, ip: &str) -> Result<bool, Error> {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("x-forwarded-for", ip)
        .body(Body::empty())?;
    let status = app.clone().oneshot(request).await?.status();
    Ok(status == StatusCode::TOO_MANY_REQUESTS)
}

#[tokio::test]
async fn each_endpoint_has_its_own_limit_for_one_address() -> Result<(), Error> {
    let app = app(2, 20)?;
    let (school, home) = ("203.0.113.10", "203.0.113.20");
    for path in ["/auth/me", "/profiles/me/addresses", "/sso/apps"] {
        assert!(!limited(&app, "GET", path, school).await?, "{path}");
        assert!(!limited(&app, "GET", path, school).await?, "{path}");
        assert!(limited(&app, "GET", path, school).await?, "{path}");
        assert!(!limited(&app, "GET", path, home).await?, "{path}");
    }
    Ok(())
}

#[tokio::test]
async fn ids_in_the_path_share_the_limit_of_their_endpoint() -> Result<(), Error> {
    let app = app(2, 20)?;
    let ip = "203.0.113.10";
    for expected in [false, false, true] {
        let path = format!("/sessions/{}/revoke", uuid::Uuid::new_v4());
        assert_eq!(limited(&app, "POST", &path, ip).await?, expected);
    }
    Ok(())
}

#[tokio::test]
async fn google_start_and_callback_do_not_use_up_each_other() -> Result<(), Error> {
    let app = app(500, 2)?;
    let ip = "203.0.113.10";
    for path in ["/sso/google", "/auth/google", "/auth/google/callback"] {
        for expected in [false, false, true] {
            assert_eq!(limited(&app, "GET", path, ip).await?, expected, "{path}");
        }
    }
    Ok(())
}
