use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::school_profile_lists::{
    Answer, public_editorial, publish, save, store_published, valid_editorial_payload,
};
use super::{TestResult, build_harness};

const LISTS: [&str; 5] = [
    "organizations",
    "milestones",
    "dayActivities",
    "letters",
    "graduates",
];

fn activity(time: &str) -> Value {
    json!({ "startTime": time, "title": "Lesson", "text": "Learning together." })
}

fn filled() -> Value {
    let mut payload = valid_editorial_payload(None, None);
    payload["organizations"] = json!([{ "name": "Committee", "text": "Parents help here." }]);
    payload["milestones"] = json!([
        { "year": "Now", "title": "Digital", "text": "Works with apps." },
        { "year": "1999", "title": "Founded", "text": "The first class." }
    ]);
    payload["dayActivities"] = json!([activity("07:00"), activity("09:30")]);
    payload["letters"] = json!([{ "name": "Active student", "needs": ["Name", "Purpose"] }]);
    payload["graduates"] = json!([
        { "name": "Further study", "interest": "Science", "text": "Study science.", "schools": ["Example School"] },
        { "name": "Other options", "interest": "Arts", "text": "Study art.", "schools": [] }
    ]);
    payload
}

async fn save_with(app: &axum::Router, pointer: &str, value: Value) -> Answer {
    let mut payload = filled();
    *payload.pointer_mut(pointer).ok_or("missing field")? = value;
    save(app, payload).await
}

#[sqlx::test(migrations = "./migrations")]
async fn school_life_is_empty_until_it_is_published(pool: PgPool) -> TestResult {
    store_published(&pool, valid_editorial_payload(None, None)).await?;
    let h = build_harness(pool)?;
    let older = public_editorial(&h.app).await?;
    assert_eq!(older["hero"]["headline"], "Madrasah Unggul Berkarakter");
    for list in LISTS {
        assert_eq!(older[list], json!([]), "{list}");
    }

    assert_eq!(save(&h.app, filled()).await?.0, StatusCode::OK);
    let hidden = public_editorial(&h.app).await?;
    for list in LISTS {
        assert_eq!(hidden[list], json!([]), "{list}");
    }

    assert_eq!(publish(&h.app).await?.0, StatusCode::OK);
    let shown = public_editorial(&h.app).await?;
    for list in LISTS {
        assert_eq!(shown[list], filled()[list], "{list}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn school_life_texts_have_limits(pool: PgPool) -> TestResult {
    let h = build_harness(pool)?;
    for (pointer, max, field) in [
        ("/organizations/0/name", 60, "organizationName"),
        ("/organizations/0/text", 500, "organizationText"),
        ("/milestones/0/year", 20, "milestoneYear"),
        ("/milestones/0/title", 60, "milestoneTitle"),
        ("/milestones/0/text", 400, "milestoneText"),
        ("/dayActivities/0/title", 40, "activityTitle"),
        ("/dayActivities/0/text", 200, "activityText"),
        ("/letters/0/name", 60, "letterName"),
        ("/letters/0/needs/0", 100, "letterNeed"),
    ] {
        let (status, body) = save_with(&h.app, pointer, json!("é".repeat(max))).await?;
        assert_eq!(status, StatusCode::OK, "{pointer} {body}");
        for wrong in ["x".repeat(max + 1), "  ".to_owned()] {
            let (status, body) = save_with(&h.app, pointer, json!(wrong)).await?;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{pointer}");
            assert_eq!(body["code"], "FIELD_LENGTH_OUT_OF_RANGE");
            assert_eq!(body["data"]["field"], field);
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn school_life_lists_have_limits(pool: PgPool) -> TestResult {
    let h = build_harness(pool)?;
    let activities = |count: usize| -> Value {
        (0..count)
            .map(|i| activity(&format!("{:02}:30", i + 5)))
            .collect()
    };
    for (pointer, max, field) in [
        ("/organizations", 8, "organizations"),
        ("/milestones", 5, "milestones"),
        ("/dayActivities", 12, "dayActivities"),
        ("/letters", 6, "letters"),
        ("/letters/0/needs", 6, "letterNeeds"),
    ] {
        let list = |count: usize| {
            let one = filled().pointer(pointer).and_then(|v| v.get(0)).cloned();
            match pointer {
                "/dayActivities" => activities(count),
                _ => json!(vec![one; count]),
            }
        };
        let (status, body) = save_with(&h.app, pointer, list(max)).await?;
        assert_eq!(status, StatusCode::OK, "{pointer} {body}");
        let (status, body) = save_with(&h.app, pointer, list(max + 1)).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{pointer}");
        assert_eq!(body["code"], "TOO_MANY_ENTRIES");
        assert_eq!(body["data"], json!({ "field": field, "max": max }));
    }
    let (status, body) = save_with(&h.app, "/letters/0/needs", json!([])).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "FIELD_REQUIRED");
    assert_eq!(body["data"]["field"], "letterNeeds");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_day_runs_in_order_inside_the_slider(pool: PgPool) -> TestResult {
    let h = build_harness(pool)?;
    let day = |times: &[&str]| -> Value { times.iter().map(|time| activity(time)).collect() };

    let mixed = day(&["21:00", "07:05", "05:00"]);
    let (status, body) = save_with(&h.app, "/dayActivities", mixed).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["data"]["draft"]["dayActivities"],
        day(&["05:00", "07:05", "21:00"])
    );

    for (times, code) in [
        (vec!["04:59"], "DAY_TIME_OUT_OF_RANGE"),
        (vec!["21:01"], "DAY_TIME_OUT_OF_RANGE"),
        (vec!["07:00", "08:00", "07:00"], "DUPLICATE_DAY_TIME"),
        (vec!["25:00"], "INVALID_TIME"),
        (vec!["noon"], "INVALID_TIME"),
        (vec![""], "INVALID_TIME"),
    ] {
        let (status, body) = save_with(&h.app, "/dayActivities", day(&times)).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{times:?}");
        assert_eq!(body["code"], code, "{times:?}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn one_broken_school_life_list_takes_nothing_else_away(pool: PgPool) -> TestResult {
    for (broken, value) in [
        ("organizations", json!([{ "name": "No text" }])),
        ("milestones", json!("text")),
        ("dayActivities", json!([activity("03:00")])),
        ("letters", json!([{ "name": "Letter", "needs": [] }])),
    ] {
        let mut stored = filled();
        stored[broken] = value;
        store_published(&pool, stored).await?;
        let h = build_harness(pool.clone())?;
        let read = public_editorial(&h.app).await?;
        assert_eq!(read["hero"]["headline"], "Madrasah Unggul Berkarakter");
        for list in LISTS {
            let expected = if list == broken {
                json!([])
            } else {
                filled()[list].clone()
            };
            assert_eq!(read[list], expected, "{broken}: {list}");
        }
    }
    Ok(())
}
