mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Calendar {
    app: TestApp,
    year: Uuid,
    holiday: Uuid,
    meeting: Uuid,
}

const URI: &str = "/academic-calendars";
const BULK: &str = "/academic-calendars/bulk";

impl Calendar {
    async fn new(pool: PgPool) -> Result<Self, Box<dyn std::error::Error>> {
        let year = sqlx::query_scalar(
            "INSERT INTO academic_years (name, start_year, is_active)
             VALUES ('2026/2027', 2026, true) RETURNING id",
        )
        .fetch_one(&pool)
        .await?;
        let mut types: Vec<Uuid> = Vec::new();
        for (name, is_holiday) in [("Libur", true), ("Rapat", false)] {
            types.push(
                sqlx::query_scalar(
                    "INSERT INTO academic_calendar_types (name, is_holiday)
                     VALUES ($1, $2) RETURNING id",
                )
                .bind(name)
                .bind(is_holiday)
                .fetch_one(&pool)
                .await?,
            );
        }
        let app = TestApp::new(pool);
        for (user, permissions) in [
            (
                "editor",
                &[
                    "academic-calendars.read",
                    "academic-calendars.create",
                    "academic-calendars.update",
                ][..],
            ),
            (
                "remover",
                &["academic-calendars.read", "academic-calendars.delete"][..],
            ),
        ] {
            app.identity.grant(user, permissions).await;
        }
        Ok(Self {
            app,
            year,
            holiday: types[0],
            meeting: types[1],
        })
    }

    async fn send(
        &self,
        method: Method,
        uri: &str,
        body: Option<Value>,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        self.app.bearer(method, uri, "editor", body).await
    }

    async fn add(
        &self,
        title: &str,
        type_id: Uuid,
        mark: Value,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let mut body = json!({ "academicYearId": self.year, "title": title, "typeId": type_id,
                               "startDate": "2026-12-14", "endDate": "2026-12-14" });
        if !mark.is_null() {
            body["isPublic"] = mark;
        }
        let (status, created) = self.send(Method::POST, URI, Some(body)).await?;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        Ok(created["data"].clone())
    }

    async fn titles(&self, uri: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let (status, body) = self.send(Method::GET, uri, None).await?;
        assert_eq!(status, StatusCode::OK, "{body}");
        let rows = body["data"].as_array().ok_or("list")?;
        assert_eq!(body["meta"]["total"], json!(rows.len()));
        let mut titles: Vec<String> = rows
            .iter()
            .filter_map(|row| row["title"].as_str().map(str::to_owned))
            .collect();
        titles.sort();
        Ok(titles)
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn an_entry_is_public_only_when_a_person_says_so(pool: PgPool) -> TestResult {
    let calendar = Calendar::new(pool).await?;
    let silent = calendar.add("Diam", calendar.holiday, Value::Null).await?;
    assert_eq!(silent["isPublic"], false);
    let shown = calendar
        .add("Tampil", calendar.meeting, json!(true))
        .await?;
    assert_eq!(shown["isPublic"], true);

    let silent_uri = format!("{URI}/{}", silent["id"].as_str().ok_or("id")?);
    let shown_uri = format!("{URI}/{}", shown["id"].as_str().ok_or("id")?);
    for (uri, change, expected) in [
        (&silent_uri, json!({ "typeId": calendar.meeting }), false),
        (&silent_uri, json!({ "typeId": calendar.holiday }), false),
        (&silent_uri, json!({ "isPublic": true }), true),
        (&shown_uri, json!({ "title": "Tetap Tampil" }), true),
        (&shown_uri, json!({ "isPublic": false }), false),
    ] {
        let (status, changed) = calendar
            .send(Method::PATCH, uri, Some(change.clone()))
            .await?;
        assert_eq!(status, StatusCode::OK, "{changed}");
        assert_eq!(changed["data"]["isPublic"], expected, "{change}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn many_entries_are_marked_at_once(pool: PgPool) -> TestResult {
    let calendar = Calendar::new(pool).await?;
    let mut ids = Vec::new();
    for title in ["A", "B", "C"] {
        let entry = calendar.add(title, calendar.meeting, Value::Null).await?;
        ids.push(entry["id"].clone());
    }
    for _time in ["first", "again"] {
        let body = json!({ "ids": [ids[0], ids[1], ids[0]], "isPublic": true });
        let (status, _) = calendar.send(Method::PATCH, BULK, Some(body)).await?;
        assert_eq!(status, StatusCode::NO_CONTENT);
        assert_eq!(
            calendar.titles(&format!("{URI}?isPublic=true")).await?,
            ["A", "B"]
        );
    }
    assert_eq!(
        calendar.titles(&format!("{URI}?isPublic=false")).await?,
        ["C"]
    );

    let missing = json!({ "ids": [ids[2], Uuid::new_v4()], "isPublic": true });
    let (status, refused) = calendar.send(Method::PATCH, BULK, Some(missing)).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(refused["code"], "CALENDAR_ENTRIES_NOT_FOUND");

    let off = json!({ "ids": [ids[0]], "isPublic": false });
    let (status, _) = calendar.send(Method::PATCH, BULK, Some(off)).await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        calendar.titles(&format!("{URI}?isPublic=true")).await?,
        ["B"],
        "a refused request marks nothing"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn marking_many_needs_the_right_to_edit_and_a_choice(pool: PgPool) -> TestResult {
    let calendar = Calendar::new(pool).await?;
    let one = json!({ "ids": [Uuid::new_v4()], "isPublic": true });
    let (status, _) = calendar
        .app
        .bearer(Method::PATCH, BULK, "remover", Some(one))
        .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    for (ids, code) in [
        (Vec::new(), "NO_CALENDAR_ENTRY_SELECTED"),
        (too_many, "TOO_MANY_IDS"),
    ] {
        let body = json!({ "ids": ids, "isPublic": true });
        let (status, refused) = calendar.send(Method::PATCH, BULK, Some(body)).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(refused["code"], code);
    }
    Ok(())
}

#[sqlx::test(migrations = false)]
async fn entries_from_before_the_mark_stay_private(pool: PgPool) -> TestResult {
    for migration in [
        include_str!("../migrations/0001_create_academic_schema.sql"),
        include_str!("../migrations/0002_time_slot_order_per_type.sql"),
        include_str!("../migrations/0003_add_semester_type_code.sql"),
        include_str!("../migrations/0004_created_and_updated_moments.sql"),
        include_str!("../migrations/0005_index_references.sql"),
        include_str!("../migrations/0006_calendar_type_holiday_mark.sql"),
        include_str!("../migrations/0007_create_subject_groups.sql"),
        "INSERT INTO academic_years (name, start_year) VALUES ('2026/2027', 2026);
         INSERT INTO academic_calendar_types (name, is_holiday) VALUES ('Libur', true);
         INSERT INTO academic_calendars (academic_year_id, type_id, title, start_date, end_date)
           SELECT y.id, t.id, 'Libur Semester', '2026-12-21', '2027-01-02'
           FROM academic_years y, academic_calendar_types t",
        include_str!("../migrations/0008_calendar_public_mark.sql"),
    ] {
        sqlx::raw_sql(migration).execute(&pool).await?;
    }
    let marks: Vec<bool> = sqlx::query_scalar("SELECT is_public FROM academic_calendars")
        .fetch_all(&pool)
        .await?;
    assert_eq!(marks, [false]);
    Ok(())
}
