use std::collections::HashMap;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use identity_service::catalog;
use identity_service::config::IdentityConfig;
use identity_service::modules::{accounts, profiles, reference_data};
use identity_service::state::IdentityState;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TOKEN: &str = "test-provisioning-token-32-chars!!";

async fn build_app(pool: PgPool) -> Result<Router, Box<dyn std::error::Error>> {
    catalog::sync::sync_catalog(&pool).await?;
    let settings = [
        (
            "DATABASE_URL",
            "postgresql://mts241:mts241@127.0.0.1:5433/postgres",
        ),
        ("NODE_ENV", "development"),
        ("JWT_SECRET", "test-jwt-secret-key-at-least-32-bytes"),
        ("PROVISIONING_SERVICE_TOKEN", TOKEN),
        ("SSO_ACCOUNTS_ORIGIN", "http://localhost:5180"),
        ("SSO_APPS", "account=http://localhost:5180/oauth/callback"),
    ];
    let settings: HashMap<String, String> = settings
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .into();
    let config = IdentityConfig::from_map(&settings)?;
    let state = IdentityState::from_config(pool, config, reqwest::Client::new());
    let routes = accounts::router()
        .merge(profiles::router())
        .merge(reference_data::router());
    Ok(routes.with_state(state))
}

async fn post(
    app: &Router,
    uri: &str,
    token: &str,
    body: &Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = Request::post(uri)
        .header("content-type", "application/json")
        .header("x-provisioning-token", token)
        .body(Body::from(body.to_string()))?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1 << 20).await?;
    Ok((
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    ))
}

fn account(id: Uuid, username: &str) -> Result<Value, bcrypt::BcryptError> {
    Ok(json!({
        "id": id, "username": username, "passwordHash": bcrypt::hash("TrainRide1234!", 4)?,
        "roleCode": "STUDENT",
        "profile": {
            "name": "Budi Santoso", "nik": "3204010101800099", "gender": "MALE",
            "birthPlace": "Bandung", "birthDate": "2010-06-15", "email": "budi@example.com"
        }
    }))
}

#[sqlx::test(migrations = "./migrations")]
async fn one_request_answers_many_accounts_in_order(pool: PgPool) -> TestResult {
    let app = build_app(pool).await?;
    let id = Uuid::new_v4();
    let (status, _) = post(&app, "/accounts", TOKEN, &account(id, "budi")?).await?;
    assert_eq!(status, StatusCode::CREATED);

    let asked = json!({ "accounts": [
        { "username": "new.student", "nik": "1" },
        { "username": " BUDI ", "nik": null },
        { "nik": " 3204010101800099 " },
        { "username": "budi@example.com" },
        { "username": "", "nik": "" }
    ]});
    let (status, body) = post(&app, "/accounts/lookups", TOKEN, &asked).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["data"],
        json!([
            { "usernameTaken": false, "nikOwnerId": null },
            { "usernameTaken": true, "nikOwnerId": null },
            { "usernameTaken": false, "nikOwnerId": id },
            { "usernameTaken": true, "nikOwnerId": null },
            { "usernameTaken": false, "nikOwnerId": null }
        ])
    );

    for (count, expected) in [(200, StatusCode::OK), (201, StatusCode::BAD_REQUEST)] {
        let asked = json!({ "accounts": vec![json!({ "nik": "1" }); count] });
        let (status, _) = post(&app, "/accounts/lookups", TOKEN, &asked).await?;
        assert_eq!(status, expected, "{count} accounts");
    }
    let (status, _) = post(&app, "/accounts/lookups", "wrong", &asked).await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn asking_twice_for_the_same_account_makes_it_once(pool: PgPool) -> TestResult {
    let app = build_app(pool.clone()).await?;
    let id = Uuid::new_v4();
    let asked = account(id, "budi")?;
    for _ in 0..2 {
        let (status, body) = post(&app, "/accounts", TOKEN, &asked).await?;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(body["data"]["id"], json!(id));
    }
    let made: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE username = 'budi'")
        .fetch_one(&pool)
        .await?;
    assert_eq!(made, 1);

    let other = account(Uuid::new_v4(), "budi")?;
    let (status, body) = post(&app, "/accounts", TOKEN, &other).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "USER_USERNAME_EXISTS");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_request_holds_five_hundred_ids_at_most(pool: PgPool) -> TestResult {
    let app = build_app(pool).await?;
    for (count, expected) in [(500, StatusCode::OK), (501, StatusCode::BAD_REQUEST)] {
        let ids = vec![Uuid::new_v4(); count];
        for (uri, asked) in [
            ("/religions/by-ids", json!({ "ids": ids })),
            ("/blood-types/by-ids", json!({ "ids": ids })),
            ("/addresses/by-user-ids", json!({ "userIds": ids })),
            ("/regions/by-codes", json!({ "codes": vec!["32"; count] })),
        ] {
            let (status, _) = post(&app, uri, TOKEN, &asked).await?;
            assert_eq!(status, expected, "{uri} with {count}");
        }
    }
    Ok(())
}
