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

    async fn save(
        &self,
        rows: &[Value],
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        self.app
            .bearer(
                Method::PUT,
                "/time-slots",
                "admin",
                Some(json!({ "slots": rows })),
            )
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

fn row(id: Option<&Value>, name: &str, order: i32, type_id: &Value) -> Value {
    json!({
        "id": id.map(|slot| slot["data"]["id"].clone()),
        "name": name, "startTime": "07:00", "endTime": "07:40", "order": order, "typeId": type_id
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn a_whole_list_is_saved_at_once_and_two_rows_swap_places(pool: PgPool) -> TestResult {
    let slots = Slots::new(pool).await?;
    let (_, first) = slots.create(&slots.daily, "07:00", "07:40").await?;
    let (_, second) = slots
        .save(&[row(None, "Jam 2", 3, &slots.daily)])
        .await
        .map(|(status, body)| {
            assert_eq!(status, StatusCode::OK, "{body}");
            (status, json!({ "data": body["data"][1] }))
        })?;

    let (status, body) = slots
        .save(&[
            row(Some(&first), "Jam B", 3, &slots.daily),
            row(Some(&second), "Jam A", 2, &slots.daily),
            row(None, "Jam C", 4, &slots.daily),
        ])
        .await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    let list: Vec<(&str, i64)> = body["data"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|slot| {
            let name = slot["name"].as_str().unwrap_or_default();
            (name, slot["order"].as_i64().unwrap_or_default())
        })
        .collect();
    assert_eq!(list, [("Jam A", 2), ("Jam B", 3), ("Jam C", 4)]);
    assert_eq!(body["data"][1]["id"], first["data"]["id"]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_refused_row_leaves_the_whole_list_as_it_was(pool: PgPool) -> TestResult {
    let slots = Slots::new(pool).await?;
    let (_, kept) = slots.create(&slots.daily, "07:00", "07:40").await?;
    let missing = json!({ "data": { "id": slots.daily } });
    let taken = [
        row(None, "Baru", 5, &slots.daily),
        row(None, "Bentrok", 2, &slots.daily),
    ];
    assert_duplicate(&slots.save(&taken).await?);
    let twice = [
        row(None, "Satu", 6, &slots.daily),
        row(None, "Dua", 6, &slots.daily),
    ];
    assert_duplicate(&slots.save(&twice).await?);
    let unknown = [
        row(Some(&kept), "Berubah", 7, &slots.daily),
        row(Some(&missing), "Tidak ada", 8, &slots.daily),
    ];
    let (status, body) = slots.save(&unknown).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "TIME_SLOT_NOT_FOUND");
    let (status, body) = slots
        .save(&[row(None, "Tipe", 9, &kept["data"]["id"])])
        .await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "TIME_SLOT_TYPE_NOT_FOUND");

    let (_, list) = slots
        .app
        .bearer(Method::GET, "/time-slots", "admin", None)
        .await?;
    assert_eq!(list["meta"]["total"], 1);
    assert_eq!(list["data"][0], kept["data"]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn saving_a_list_needs_the_right_for_what_it_does(pool: PgPool) -> TestResult {
    let slots = Slots::new(pool).await?;
    let (_, slot) = slots.create(&slots.daily, "07:00", "07:40").await?;
    slots
        .app
        .identity
        .grant("editor", &["time-slots.update"])
        .await;
    let change = json!({ "slots": [row(Some(&slot), "Jam 1", 2, &slots.daily)] });
    let (status, _) = slots
        .app
        .bearer(Method::PUT, "/time-slots", "editor", Some(change))
        .await?;
    assert_eq!(status, StatusCode::OK);
    let addition = json!({ "slots": [row(None, "Jam 2", 3, &slots.daily)] });
    let (status, _) = slots
        .app
        .bearer(Method::PUT, "/time-slots", "editor", Some(addition))
        .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    Ok(())
}
