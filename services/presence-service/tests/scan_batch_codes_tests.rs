mod common;

use axum::http::header::AUTHORIZATION;
use axum::http::{Method, StatusCode};
use common::{TestHarness, TestResult, send_request};
use jiff::SignedDuration;
use presence_service::shared::device_auth::issue_device_token;
use serde_json::{Value, json};
use service_kit::profiles::NameProfile;
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use uuid::Uuid;

const CARD: &str = "CARD-0123456789-0123456789-0123456789-0123456789-0123456789-0123";

async fn seed_device(pool: &PgPool) -> Result<String, sqlx::Error> {
    let (token, token_hash) = issue_device_token();
    sqlx::query("INSERT INTO presence_devices (name, token_hash) VALUES ('Gerbang', $1)")
        .bind(token_hash)
        .execute(pool)
        .await?;
    Ok(token)
}

async fn seed_card(pool: &PgPool, harness: &TestHarness) -> Result<(), sqlx::Error> {
    let user_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO presence_credentials (user_id, subject_type, code, status, issued_at)
         VALUES ($1, 'EMPLOYEE', $2, 'ACTIVE', '2026-08-01T00:00:00Z')",
    )
    .bind(user_id)
    .bind(CARD)
    .execute(pool)
    .await?;
    harness
        .profile_lookup
        .insert(NameProfile {
            user_id,
            username: "emp-1".to_owned(),
            is_active: true,
            name: "Hendra".to_owned(),
            avatar_storage_key: None,
        })
        .await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_code_that_no_card_can_have_does_not_hold_back_the_other_scans(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let token = seed_device(&pool).await?;
    seed_card(&pool, &harness).await?;
    let now = jakarta_tz().to_timestamp(jiff::civil::date(2026, 8, 10).at(8, 0, 0, 0))?;
    harness.clock.set(now);
    let (too_long, blank, good) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let at = |minutes: i64| now - SignedDuration::from_mins(minutes);
    let body = json!({ "scans": [
        { "code": format!("{CARD}X"), "clientEventId": too_long, "occurredAt": at(30) },
        { "code": "  ", "clientEventId": blank, "occurredAt": at(20) },
        { "code": CARD, "clientEventId": good, "occurredAt": at(10) }
    ] });

    for _ in 0..2 {
        let (status, answer) = send_request(
            &harness.router,
            Method::POST,
            "/presence/scans/batch",
            &[(AUTHORIZATION, format!("Bearer {token}"))],
            Some(body.clone()),
        )
        .await?;
        assert_eq!(status, StatusCode::CREATED);
        let settled: Vec<(&Value, &Value, &Value)> = answer["data"]
            .as_array()
            .ok_or("batch array")?
            .iter()
            .map(|row| (&row["clientEventId"], &row["outcome"], &row["accepted"]))
            .collect();
        assert_eq!(
            settled,
            vec![
                (&json!(too_long), &json!("REJECTED_UNKNOWN"), &json!(true)),
                (&json!(blank), &json!("REJECTED_UNKNOWN"), &json!(true)),
                (&json!(good), &json!("ACCEPTED"), &json!(true)),
            ]
        );
    }
    let kept: Vec<(String, String)> =
        sqlx::query_as("SELECT presented_code, outcome FROM presence_scans ORDER BY occurred_at")
            .fetch_all(&pool)
            .await?;
    assert_eq!(
        kept,
        vec![
            (CARD.to_owned(), "REJECTED_UNKNOWN".to_owned()),
            (String::new(), "REJECTED_UNKNOWN".to_owned()),
            (CARD.to_owned(), "ACCEPTED".to_owned()),
        ]
    );
    Ok(())
}
