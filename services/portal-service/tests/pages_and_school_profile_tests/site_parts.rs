use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::school_profile_lists::{
    Answer, public_editorial, publish, save, store_published, valid_editorial_payload,
};
use super::{TestResult, build_harness};

fn facility(building: &str) -> Value {
    json!({ "building": building, "name": "Place", "text": "What it is for." })
}

fn uniform(day: i32) -> Value {
    json!({ "dayOfWeek": day, "outfit": "LOGO_BATIK" })
}

fn text(title: &str) -> Value {
    json!({ "title": title, "text": "One sentence." })
}

fn parts() -> [(&'static str, Value, Value); 7] {
    [
        ("facilities", json!([facility("MOSQUE")]), json!([])),
        (
            "uniforms",
            json!([uniform(1), { "dayOfWeek": 6, "outfit": "SCOUT" }]),
            json!([]),
        ),
        (
            "video",
            json!({ "videoId": "dQw4w9WgXcQ", "title": "Tour" }),
            Value::Null,
        ),
        (
            "visit",
            json!({ "days": [1, 3], "times": ["08:00", "13:00"], "maxPeople": 40 }),
            Value::Null,
        ),
        (
            "pillars",
            json!([text("One"), text("Two"), text("Three")]),
            json!([]),
        ),
        ("supportWays", json!([text("Share")]), json!([])),
        (
            "safetyGuides",
            json!({ "victim": ["Tell a teacher."], "witness": [], "parent": ["Listen."] }),
            json!({ "victim": [], "witness": [], "parent": [] }),
        ),
    ]
}

fn filled() -> Value {
    let mut payload = valid_editorial_payload(None, None);
    for (part, value, _) in parts() {
        payload[part] = value;
    }
    payload
}

async fn save_with(app: &axum::Router, pointer: &str, value: Value) -> Answer {
    let mut payload = filled();
    *payload.pointer_mut(pointer).ok_or("missing field")? = value;
    save(app, payload).await
}

#[sqlx::test(migrations = "./migrations")]
async fn site_parts_are_empty_until_they_are_published(pool: PgPool) -> TestResult {
    store_published(&pool, valid_editorial_payload(None, None)).await?;
    let h = build_harness(pool)?;
    let older = public_editorial(&h.app).await?;
    assert_eq!(older["hero"]["headline"], "Madrasah Unggul Berkarakter");
    let (status, body) = save(&h.app, filled()).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    let hidden = public_editorial(&h.app).await?;
    for (part, _, empty) in parts() {
        assert_eq!(older[part], empty, "{part}");
        assert_eq!(hidden[part], empty, "{part}");
    }
    assert_eq!(publish(&h.app).await?.0, StatusCode::OK);
    let shown = public_editorial(&h.app).await?;
    for (part, value, _) in parts() {
        assert_eq!(shown[part], value, "{part}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn one_broken_site_part_takes_nothing_else_away(pool: PgPool) -> TestResult {
    for (broken, value) in [
        ("facilities", json!([facility("CASTLE")])),
        ("uniforms", json!([uniform(9)])),
        (
            "video",
            json!({ "videoId": "javascript:", "title": "Tour" }),
        ),
        ("visit", json!({ "days": [], "times": [], "maxPeople": 1 })),
        ("pillars", json!([text("One")])),
        ("supportWays", json!([text("12345678")])),
        ("safetyGuides", json!("text")),
    ] {
        let mut stored = filled();
        stored[broken] = value;
        store_published(&pool, stored).await?;
        let h = build_harness(pool.clone())?;
        let read = public_editorial(&h.app).await?;
        assert_eq!(read["hero"]["headline"], "Madrasah Unggul Berkarakter");
        for (part, value, empty) in parts() {
            let expected = if part == broken { empty } else { value };
            assert_eq!(read[part], expected, "{broken}: {part}");
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn site_part_texts_have_limits(pool: PgPool) -> TestResult {
    let h = build_harness(pool)?;
    for (pointer, max, field) in [
        ("/facilities/0/name", 40, "facilityName"),
        ("/facilities/0/text", 200, "facilityText"),
        ("/video/title", 100, "videoTitle"),
        ("/pillars/0/title", 40, "pillarTitle"),
        ("/pillars/0/text", 250, "pillarText"),
        ("/supportWays/0/title", 40, "supportTitle"),
        ("/supportWays/0/text", 200, "supportText"),
        ("/safetyGuides/victim/0", 200, "safetyStep"),
    ] {
        let (status, body) = save_with(&h.app, pointer, json!("é".repeat(max))).await?;
        assert_eq!(status, StatusCode::OK, "{pointer} {body}");
        for wrong in ["x".repeat(max + 1), " ".to_owned()] {
            let (status, body) = save_with(&h.app, pointer, json!(wrong)).await?;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{pointer}");
            assert_eq!(body["code"], "FIELD_LENGTH_OUT_OF_RANGE");
            assert_eq!(body["data"]["field"], field);
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn wrong_site_parts_are_refused_with_their_reason(pool: PgPool) -> TestResult {
    let h = build_harness(pool)?;
    let ways = |count: usize| -> Value { json!(vec![text("Way"); count]) };
    for (pointer, value, code) in [
        (
            "/facilities",
            json!([facility("FIELD"), facility("FIELD")]),
            "DUPLICATE_ENTRIES",
        ),
        (
            "/uniforms",
            json!([uniform(2), uniform(2)]),
            "DUPLICATE_ENTRIES",
        ),
        ("/uniforms/0/dayOfWeek", json!(0), "FIELD_OUT_OF_RANGE"),
        ("/uniforms/0/dayOfWeek", json!(8), "FIELD_OUT_OF_RANGE"),
        ("/video/videoId", json!("dQw4w9WgXc"), "INVALID_VIDEO"),
        ("/video/videoId", json!("dQw4w9WgX/Q"), "INVALID_VIDEO"),
        (
            "/video/videoId",
            json!("https://youtu.be/dQw4w9WgXcQ"),
            "INVALID_VIDEO",
        ),
        ("/visit/days", json!([]), "FIELD_REQUIRED"),
        ("/visit/days", json!([7, 8]), "FIELD_OUT_OF_RANGE"),
        ("/visit/days", json!([1, 1]), "DUPLICATE_ENTRIES"),
        ("/visit/times", json!([]), "FIELD_REQUIRED"),
        ("/visit/times", json!(["08.00"]), "INVALID_TIME"),
        (
            "/visit/times",
            json!(["08:00", "08:00"]),
            "DUPLICATE_ENTRIES",
        ),
        (
            "/visit/times",
            json!([
                "08:00", "09:00", "10:00", "11:00", "12:00", "13:00", "14:00"
            ]),
            "TOO_MANY_ENTRIES",
        ),
        ("/visit/maxPeople", json!(0), "FIELD_OUT_OF_RANGE"),
        ("/visit/maxPeople", json!(201), "FIELD_OUT_OF_RANGE"),
        ("/pillars", ways(2), "THREE_PILLARS_REQUIRED"),
        ("/pillars", ways(4), "THREE_PILLARS_REQUIRED"),
        ("/supportWays", ways(5), "TOO_MANY_ENTRIES"),
        (
            "/supportWays/0/text",
            json!("Send to 12345678."),
            "LONG_NUMBER_NOT_ALLOWED",
        ),
        (
            "/supportWays/0/title",
            json!("0812345678"),
            "LONG_NUMBER_NOT_ALLOWED",
        ),
        (
            "/safetyGuides/witness",
            json!(vec!["Step"; 7]),
            "TOO_MANY_ENTRIES",
        ),
    ] {
        let (status, body) = save_with(&h.app, pointer, value.clone()).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{pointer} {value}");
        assert_eq!(body["code"], code, "{pointer} {value}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn site_parts_are_stored_tidy(pool: PgPool) -> TestResult {
    let h = build_harness(pool)?;
    let mut payload = filled();
    payload["uniforms"] = json!([uniform(5), uniform(1)]);
    payload["visit"] = json!({ "days": [6, 2], "times": ["13:00", "08:00"], "maxPeople": 200 });
    payload["supportWays"][0]["text"] = json!("Ask in 2026-2027, room 1234567.");
    let (status, body) = save(&h.app, payload).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    let draft = &body["data"]["draft"];
    assert_eq!(draft["uniforms"][0]["dayOfWeek"], 1);
    assert_eq!(draft["visit"]["days"], json!([2, 6]));
    assert_eq!(draft["visit"]["times"], json!(["08:00", "13:00"]));
    Ok(())
}
