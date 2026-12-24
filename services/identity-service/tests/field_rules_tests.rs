use std::collections::HashMap;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, Request, StatusCode};
use identity_service::catalog;
use identity_service::config::IdentityConfig;
use identity_service::modules::accounts;
use identity_service::state::IdentityState;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;
type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "test-provisioning-token-32-chars!!";
const NIK: &str = "3204010101800099";

async fn start(pool: &PgPool) -> Outcome<Router> {
    catalog::sync::sync_catalog(pool).await?;
    let settings = HashMap::from(
        [
            (
                "DATABASE_URL",
                "postgresql://mts241:mts241@127.0.0.1:5433/postgres",
            ),
            ("NODE_ENV", "development"),
            ("JWT_SECRET", "test-jwt-secret-key-at-least-32-bytes"),
            ("PROVISIONING_SERVICE_TOKEN", PROV_TOKEN),
            ("SSO_ACCOUNTS_ORIGIN", "http://localhost:5180"),
            ("SSO_APPS", "account=http://localhost:5180/oauth/callback"),
        ]
        .map(|(name, value)| (name.to_owned(), value.to_owned())),
    );
    let config = IdentityConfig::from_map(&settings)?;
    let state = IdentityState::from_config(pool.clone(), config, reqwest::Client::new());
    Ok(accounts::router().with_state(state))
}

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    body: &Value,
) -> Outcome<(StatusCode, Value)> {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-provisioning-token", PROV_TOKEN)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await?;
    Ok((
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    ))
}

fn account(username: &str, changes: &Value) -> Value {
    let mut profile = json!({
        "name": "Budi Santoso", "nik": NIK, "gender": "MALE",
        "birthPlace": "Bandung", "birthDate": "1980-06-15"
    });
    if let (Some(profile), Some(changes)) = (profile.as_object_mut(), changes.as_object()) {
        profile.extend(changes.clone());
    }
    json!({
        "username": username,
        "passwordHash": "$2b$04$abcdefghijklmnopqrstuuKq0a0z0z0z0z0z0z0z0z0z0z0z0z0z0",
        "roleCode": "TEACHER",
        "profile": profile
    })
}

async fn contact(
    pool: &PgPool,
    user_id: Uuid,
) -> Outcome<(String, Option<String>, Option<String>)> {
    Ok(
        sqlx::query_as("SELECT nik, email, phone FROM profiles WHERE user_id = $1")
            .bind(user_id)
            .fetch_one(pool)
            .await?,
    )
}

#[sqlx::test(migrations = "./migrations")]
async fn a_new_account_needs_a_valid_nik_email_and_phone(pool: PgPool) -> TestResult {
    let app = start(&pool).await?;
    for (changes, code, field) in [
        (json!({ "nik": "123" }), "NIK_INVALID", "nik"),
        (json!({ "email": "budi" }), "EMAIL_INVALID", "email"),
        (json!({ "phone": "0221234567" }), "PHONE_INVALID", "phone"),
    ] {
        let (status, body) = send(
            &app,
            Method::POST,
            "/accounts",
            &account("guru.salah", &changes),
        )
        .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["code"], code);
        assert_eq!(body["data"]["field"], field);
    }

    let changes = json!({ "email": " Budi@Example.com ", "phone": "+62 812-3456-789" });
    let (status, body) = send(
        &app,
        Method::POST,
        "/accounts",
        &account("guru.benar", &changes),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let user_id = body["data"]["id"].as_str().ok_or("no id")?.parse()?;
    let (nik, email, phone) = contact(&pool, user_id).await?;
    assert_eq!(nik, NIK);
    assert_eq!(email.as_deref(), Some("budi@example.com"));
    assert_eq!(phone.as_deref(), Some("08123456789"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_old_invalid_value_stays_until_somebody_changes_it(pool: PgPool) -> TestResult {
    let app = start(&pool).await?;
    let (status, body) = send(
        &app,
        Method::POST,
        "/accounts",
        &account("guru.lama", &json!({})),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let user_id: Uuid = body["data"]["id"].as_str().ok_or("no id")?.parse()?;
    sqlx::query(
        "UPDATE profiles SET nik = '123', email = 'lama', phone = '022' WHERE user_id = $1",
    )
    .bind(user_id)
    .execute(&pool)
    .await?;
    let uri = format!("/accounts/{user_id}/profile");

    let unchanged = json!({ "name": "Budi Baru", "nik": "123", "email": "lama", "phone": "022" });
    let (status, body) = send(&app, Method::PATCH, &uri, &unchanged).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (nik, email, phone) = contact(&pool, user_id).await?;
    assert_eq!(nik, "123");
    assert_eq!(email.as_deref(), Some("lama"));
    assert_eq!(phone.as_deref(), Some("022"));

    let (status, body) = send(&app, Method::PATCH, &uri, &json!({ "phone": "023" })).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["code"], "PHONE_INVALID");
    Ok(())
}
