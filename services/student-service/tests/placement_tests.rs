mod common;
mod placement_world;

use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::Mock;
use wiremock::ResponseTemplate;
use wiremock::matchers::{method, path_regex};

use common::PROVISIONING_TOKEN;
use placement_world::{
    ENTRIES, Entry, FIRST_FREE, FULL, NO_SEATS, OPEN, SOURCE, TestResult, World, ok, profile_json,
};

async fn refusals(
    world: &World,
    class: (Uuid, &str),
    entries: impl IntoIterator<Item = Entry>,
    is_expected: impl Fn(u16, &str) -> bool,
) -> TestResult<Vec<String>> {
    let mut problems = Vec::new();
    for entry in entries {
        let request = world.prepare(entry, class).await?;
        let before = world.snapshot().await?;
        let result = world.attempt(&request).await?;
        let is_saved = world.snapshot().await? != before;
        let is_refused = matches!(&result, Err((status, text)) if is_expected(*status, text));
        if is_saved || !is_refused {
            problems.push(format!("{entry:?} saved={is_saved} {result:?}"));
        }
    }
    Ok(problems)
}

#[sqlx::test(migrations = "./migrations")]
async fn a_full_class_rejects_every_entry_and_saves_nothing(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    let full = &world.rooms[FULL];
    let problems = refusals(&world, (full.id, &full.code), ENTRIES, |status, text| {
        matches!(status, 0 | 400) && text.contains("8-R0") && text.contains("\"missing\":1")
    })
    .await?;
    assert_eq!(problems, [] as [String; 0]);
    let created = world.identity_calls("POST", "/accounts").await;
    assert_eq!(created, 3);
    assert_eq!(world.identity_calls("DELETE", "").await, created);
    assert_eq!(world.identity_calls("PATCH", "/profile").await, 0);
    assert_eq!(world.identity_calls("POST", "/roles").await, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_class_without_a_capacity_is_full_not_unlimited(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    let room = &world.rooms[NO_SEATS];
    let problems = refusals(&world, (room.id, &room.code), ENTRIES, |status, text| {
        matches!(status, 0 | 400) && text.contains("\"missing\":1")
    })
    .await?;
    assert_eq!(problems, [] as [String; 0]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_unknown_class_is_not_found_for_every_entry(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    let unknown = (Uuid::new_v4(), "HILANG");
    let problems = refusals(&world, unknown, ENTRIES, |status, _| {
        matches!(status, 0 | 404)
    })
    .await?;
    assert_eq!(problems, [] as [String; 0]);
    assert_eq!(world.identity_calls("POST", "/accounts").await, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_last_seat_is_given_once_to_parallel_requests(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    let mut problems = Vec::new();
    for (index, entry) in ENTRIES.into_iter().enumerate() {
        let room = &world.rooms[FIRST_FREE + index];
        let first = world.prepare(entry, (room.id, &room.code)).await?;
        let second = world.prepare(entry, (room.id, &room.code)).await?;
        let (one, two) = tokio::join!(world.attempt(&first), world.attempt(&second));
        let (one, two) = (one?, two?);
        let taken = world.occupancy(FIRST_FREE + index).await?;
        if one.is_ok() == two.is_ok() || taken != 1 {
            problems.push(format!("{entry:?} taken={taken} {one:?} {two:?}"));
        }
    }
    assert_eq!(problems, [] as [String; 0]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_class_without_an_active_semester_is_refused_before_anything_is_created(
    pool: PgPool,
) -> TestResult {
    let world = World::start(pool, false).await?;
    let open = &world.rooms[OPEN];
    let entries = ENTRIES
        .into_iter()
        .filter(|entry| entry.needs_active_semester());
    let problems = refusals(&world, (open.id, &open.code), entries, |status, text| {
        matches!(status, 0 | 409) && text.contains("NO_ACTIVE_SEMESTER")
    })
    .await?;
    assert_eq!(problems, [] as [String; 0]);
    assert_eq!(world.identity_calls("POST", "").await, 0);
    assert_eq!(world.identity_calls("PATCH", "").await, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_student_listed_twice_takes_one_seat(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    let room = &world.rooms[FIRST_FREE];
    let student = world.student().await?;
    let row = json!({ "studentId": student, "classroomId": room.id, "semesterId": world.semester });
    let body = json!({ "enrollments": [row, row] });
    let (status, body) = world.post("/student-enrollments/bulk", &body).await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        (&body["data"]["created"], &body["data"]["skipped"]),
        (&json!(1), &json!(1))
    );

    let room = &world.rooms[FIRST_FREE + 1];
    let promoted = world.student().await?;
    world
        .enroll(promoted, SOURCE, world.source_semester)
        .await?;
    let body = world.promotion(&[(promoted, room.id), (promoted, room.id)]);
    let (status, body) = world.post("/student-promotions", &body).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (&body["data"]["promoted"], &body["data"]["skipped"]),
        (&json!(1), &json!(1))
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn rollover_restores_deleted_rows_and_may_exceed_the_capacity(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    let mut students = Vec::new();
    for _ in 0..3 {
        let student = world.student().await?;
        world.enroll(student, SOURCE, world.source_semester).await?;
        students.push(student);
    }
    let deleted = world.enroll(students[0], OPEN, world.semester).await?;
    sqlx::query(
        "UPDATE student_enrollments SET deleted_at = now(), ended_at = now() WHERE id = $1",
    )
    .bind(deleted)
    .execute(&world.pool)
    .await?;
    let source = world.rooms[SOURCE].id.to_string();
    let body = json!({
        "sourceSemesterId": world.source_semester,
        "targetSemesterId": world.semester,
        "classroomIdMap": { source: world.rooms[FULL].id }
    });
    let request = Request::post("/student-enrollments/rollover")
        .header("x-provisioning-token", PROVISIONING_TOKEN)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))?;
    let (status, body) = world.send(request).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"], json!({ "created": 3, "skipped": 0 }));
    assert_eq!(world.occupancy(FULL).await?, 4);
    let restored: bool = sqlx::query_scalar(
        "SELECT deleted_at IS NULL AND ended_at IS NULL FROM student_enrollments WHERE id = $1",
    )
    .bind(deleted)
    .fetch_one(&world.pool)
    .await?;
    assert!(restored);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn promotion_and_its_preview_name_every_full_class(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    let targets = [FULL, FULL, FIRST_FREE, FIRST_FREE, FIRST_FREE, OPEN];
    let mut moves = Vec::new();
    for room in targets {
        let student = world.student().await?;
        world.enroll(student, SOURCE, world.source_semester).await?;
        moves.push((student, world.rooms[room].id));
    }
    moves.push((world.student().await?, world.rooms[OPEN].id));
    let before = world.snapshot().await?;
    let input = world.promotion(&moves);

    let (status, preview) = world.post("/student-promotions/preview", &input).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(preview["data"]["totalStudents"], 7);
    let mut full = preview["data"]["fullClasses"]
        .as_array()
        .cloned()
        .ok_or("no fullClasses")?;
    full.sort_by_key(|class| class["classroomName"].to_string());
    let expected = |room: usize, enrolled: i64, incoming: i64, missing: i64| {
        json!({
            "classroomId": world.rooms[room].id,
            "classroomName": world.rooms[room].code,
            "capacity": 1,
            "enrolled": enrolled,
            "incoming": incoming,
            "missingSeats": missing
        })
    };
    assert_eq!(
        full,
        [expected(FULL, 1, 2, 2), expected(FIRST_FREE, 0, 3, 2)]
    );

    let (status, body) = world.post("/student-promotions", &input).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "CLASS_FULL");
    let mut refused: Vec<_> = body["data"]["classes"]
        .as_array()
        .ok_or("no classes")?
        .iter()
        .map(|class| json!([class["code"], class["missing"]]))
        .collect();
    refused.sort_by_key(Value::to_string);
    assert_eq!(refused, [json!(["8-R0", 2]), json!(["8-R3", 2])]);
    assert_eq!(world.snapshot().await?, before);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_imported_class_moves_the_student_once_and_keeps_dropped_students_out(
    pool: PgPool,
) -> TestResult {
    let world = World::start(pool, true).await?;
    let room = world.rooms[FIRST_FREE].clone();
    let request = world
        .prepare(Entry::ImportExisting, (room.id, &room.code))
        .await?;
    for _ in 0..2 {
        assert_eq!(world.attempt(&request).await?, Ok(()));
        assert_eq!(world.occupancy(FIRST_FREE).await?, 1);
        assert_eq!(world.occupancy(OPEN).await?, 0);
    }
    let other = world.rooms[FIRST_FREE + 1].clone();
    let dropped = world
        .prepare(Entry::ImportExisting, (other.id, &other.code))
        .await?;
    sqlx::query("UPDATE student_enrollments SET status = 'DROPPED'")
        .execute(&world.pool)
        .await?;
    let before = world.snapshot().await?;
    assert!(world.attempt(&dropped).await?.is_err());
    assert_eq!(world.snapshot().await?, before);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_pupil_refused_by_a_full_class_can_join_another_class_with_the_same_account_data(
    pool: PgPool,
) -> TestResult {
    let world = World::start(pool, true).await?;
    let full = &world.rooms[FULL];
    let other = &world.rooms[FIRST_FREE];
    let body = |classroom_id: Uuid| {
        json!({
            "username": "reuse.pupil",
            "password": "SantriPass2026!",
            "name": "Siswa Ulang",
            "nik": "3204019999000001",
            "gender": "MALE",
            "birthPlace": "Bandung",
            "birthDate": "2011-04-12",
            "nis": "2026999",
            "nisn": "0099999999",
            "classroomId": classroom_id
        })
    };
    let (first_status, first_body) = world.post("/students", &body(full.id)).await?;
    assert_eq!(first_status, StatusCode::BAD_REQUEST);
    assert_eq!(first_body["code"], "CLASS_FULL");
    let (second_status, second_body) = world.post("/students", &body(other.id)).await?;
    assert_eq!(second_status, StatusCode::CREATED);
    assert!(second_body["data"]["userId"].is_string());
    assert_eq!(world.identity_calls("POST", "/accounts").await, 2);
    assert_eq!(world.identity_calls("DELETE", "/take-back").await, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_pupil_refused_by_a_full_class_falls_back_to_deprovision_when_take_back_fails(
    pool: PgPool,
) -> TestResult {
    let world = World::start(pool, true).await?;
    let full = &world.rooms[FULL];
    Mock::given(method("DELETE"))
        .and(path_regex("^/accounts/[^/]+/take-back$"))
        .respond_with(ResponseTemplate::new(500))
        .with_priority(1)
        .mount(&world.server)
        .await;
    Mock::given(method("DELETE"))
        .and(path_regex("^/accounts/[^/]+$"))
        .respond_with(ResponseTemplate::new(204))
        .with_priority(1)
        .expect(1)
        .mount(&world.server)
        .await;
    let (status, body) = world
        .post(
            "/students",
            &json!({
                "username": "fallback.pupil",
                "password": "SantriPass2026!",
                "name": "Siswa Fallback",
                "nik": "3204019999000002",
                "gender": "MALE",
                "birthPlace": "Bandung",
                "birthDate": "2011-04-12",
                "nis": "2026998",
                "nisn": "0099999998",
                "classroomId": full.id
            }),
        )
        .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "CLASS_FULL");
    world.server.verify().await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_import_waits_for_the_enrollment_without_holding_the_student(
    pool: PgPool,
) -> TestResult {
    let world = World::start(pool, true).await?;
    let room = world.rooms[FIRST_FREE].clone();
    let slow = ok(&profile_json()).set_delay(Duration::from_millis(700));
    Mock::given(path_regex("/profile$"))
        .respond_with(slow)
        .with_priority(1)
        .mount(&world.server)
        .await;
    let request = world
        .prepare(Entry::ImportExisting, (room.id, &room.code))
        .await?;
    let dropping = async {
        for _ in 0..500 {
            if world.identity_calls("PATCH", "/profile").await > 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let mut tx = world.pool.begin().await?;
        sqlx::query("SELECT id FROM student_enrollments FOR UPDATE")
            .execute(&mut *tx)
            .await?;
        tokio::time::sleep(Duration::from_millis(1500)).await;
        sqlx::query("SET LOCAL lock_timeout = '300ms'")
            .execute(&mut *tx)
            .await?;
        sqlx::query("SELECT id FROM students FOR UPDATE")
            .execute(&mut *tx)
            .await?;
        TestResult::Ok(tx.commit().await?)
    };
    let (imported, dropped) = tokio::join!(world.attempt(&request), dropping);
    dropped?;
    assert_eq!(imported?, Ok(()));
    Ok(())
}
