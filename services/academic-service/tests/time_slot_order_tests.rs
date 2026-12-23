mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult};
use serde_json::{Value, json};
use sqlx::PgPool;

struct Slots {
    app: TestApp,
    daily: Value,
    friday: Value,
}

impl Slots {
    async fn new(pool: PgPool) -> Result<Self, Box<dyn std::error::Error>> {
        let app = TestApp::new(pool);
        app.identity
            .grant(
                "admin",
                &[
                    "time-slots.read",
                    "time-slots.create",
                    "time-slots.update",
                    "time-slots.delete",
                ],
            )
            .await;
        let mut types = Vec::new();
        for code in ["LESSON", "FRIDAY"] {
            let body = json!({ "code": code, "name": code });
            let (status, body) = app
                .bearer(Method::POST, "/time-slots/types", "admin", Some(body))
                .await?;
            assert_eq!(status, StatusCode::CREATED);
            types.push(body["data"]["id"].clone());
        }
        let friday = types.pop().unwrap_or_default();
        let daily = types.pop().unwrap_or_default();
        Ok(Self { app, daily, friday })
    }

    async fn create(
        &self,
        type_id: &Value,
        start: &str,
        end: &str,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        let body = json!({
            "name": start, "startTime": start, "endTime": end, "order": 2, "typeId": type_id
        });
        self.app
            .bearer(Method::POST, "/time-slots", "admin", Some(body))
            .await
    }

    async fn send(
        &self,
        method: Method,
        slot: &Value,
        body: Option<Value>,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        let id = slot["data"]["id"].as_str().unwrap_or_default();
        self.app
            .bearer(method, &format!("/time-slots/{id}"), "admin", body)
            .await
    }
}

fn assert_duplicate(answer: &(StatusCode, Value)) {
    assert_eq!(answer.0, StatusCode::CONFLICT);
    assert_eq!(answer.1["code"], "DUPLICATE_TIME_SLOT_ORDER");
}

#[sqlx::test(migrations = "./migrations")]
async fn an_order_is_unique_within_one_type(pool: PgPool) -> TestResult {
    let slots = Slots::new(pool).await?;
    let (status, later) = slots.create(&slots.daily, "07:40", "08:20").await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_duplicate(&slots.create(&slots.daily, "09:00", "09:40").await?);
    let (status, _) = slots.create(&slots.friday, "07:30", "08:00").await?;
    assert_eq!(status, StatusCode::CREATED);

    let (_, list) = slots
        .app
        .bearer(Method::GET, "/time-slots", "admin", None)
        .await?;
    assert_eq!(list["data"][0]["startTime"], "07:30");
    assert_eq!(list["data"][1]["startTime"], "07:40");

    let (status, _) = slots.send(Method::DELETE, &later, None).await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = slots.create(&slots.daily, "09:00", "09:40").await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_slot_cannot_move_to_a_type_that_has_its_order(pool: PgPool) -> TestResult {
    let slots = Slots::new(pool).await?;
    slots.create(&slots.daily, "07:40", "08:20").await?;
    let (_, friday) = slots.create(&slots.friday, "07:30", "08:00").await?;

    let to_daily = json!({ "typeId": slots.daily });
    assert_duplicate(&slots.send(Method::PATCH, &friday, Some(to_daily)).await?);
    let free = json!({ "typeId": slots.daily, "order": 3 });
    let (status, _) = slots.send(Method::PATCH, &friday, Some(free)).await?;
    assert_eq!(status, StatusCode::OK);
    let taken = json!({ "order": 2 });
    assert_duplicate(&slots.send(Method::PATCH, &friday, Some(taken)).await?);
    Ok(())
}
