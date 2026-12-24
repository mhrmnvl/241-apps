mod common;
mod placement_world;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use placement_world::{ENTRIES, Entry, FULL, OPEN, TestResult, World};

fn expected_action(entry: Entry) -> &'static str {
    match entry {
        Entry::BulkCreate => "enrollments.create",
        Entry::Transfer | Entry::BulkTransfer => "enrollments.transfer",
        Entry::NewStudent | Entry::NewWithParents => "students.create",
        Entry::ImportNew | Entry::ImportExisting => "students.import",
        Entry::Admission => "students.enroll",
        Entry::Promotion => "enrollments.promote",
    }
}

async fn audit_records(world: &World) -> TestResult<Vec<Value>> {
    let requests = world.server.received_requests().await.unwrap_or_default();
    requests
        .iter()
        .filter(|request| request.url.path() == "/audit-logs")
        .map(|request| Ok(serde_json::from_slice(&request.body)?))
        .collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn every_saved_entry_leaves_one_record_without_personal_data(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    let room = &world.rooms[OPEN];
    for (index, entry) in ENTRIES.into_iter().enumerate() {
        let request = world.prepare(entry, (room.id, &room.code)).await?;
        let result = world.attempt(&request).await?;
        assert_eq!(result, Ok(()), "{entry:?}");

        let records = audit_records(&world).await?;
        assert_eq!(records.len(), index + 1, "{entry:?}");
        let record = &records[index];
        assert_eq!(record["action"], expected_action(entry));
        assert!(record["userId"].is_string(), "{record}");
        let text = record.to_string();
        for value in ["320401", "Siswa Baru", "SantriPass2026!", "2011-04-12"] {
            assert!(!text.contains(value), "{entry:?} {text}");
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_refused_entry_leaves_no_record(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    let room = &world.rooms[FULL];
    for entry in ENTRIES {
        let request = world.prepare(entry, (room.id, &room.code)).await?;
        assert!(world.attempt(&request).await?.is_err(), "{entry:?}");
    }
    assert_eq!(audit_records(&world).await?, [] as [Value; 0]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_update_records_the_names_of_the_sent_fields(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    let student = world.student().await?;
    let uri = format!("/students/{student}");
    let body = json!({ "nis": "7712345678", "3204011111111111": "x" });

    let request = Request::builder()
        .method(Method::PATCH)
        .uri(&uri)
        .header("authorization", "Bearer admin")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))?;
    let (status, answer) = world.send(request).await?;

    assert_eq!(status, StatusCode::OK, "{answer}");
    let records = audit_records(&world).await?;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["action"], "students.update");
    assert_eq!(records[0]["resourceId"], student.to_string());
    assert_eq!(records[0]["metadata"], json!({ "fields": ["nis"] }));
    Ok(())
}
