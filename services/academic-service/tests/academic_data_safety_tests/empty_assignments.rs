use std::time::Duration;

use academic_service::clients::employee_lookup::EmployeeRef;
use academic_service::seeds::timetable;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use service_kit::profiles::NameProfile;
use sqlx::PgPool;
use uuid::Uuid;

use super::{Fixture, assignment, other_semester, schedule, setup};
use crate::common::TestResult;

fn list_path(f: &Fixture) -> String {
    format!(
        "/teaching-assignments/unscheduled?semesterId={}",
        f.semester
    )
}

fn remove_path(id: Uuid) -> String {
    format!("/teaching-assignments/{id}/remove-empty")
}

async fn list(f: &Fixture) -> Result<Value, Box<dyn std::error::Error>> {
    let (status, body) = f.app.internal(Method::GET, &list_path(f), None).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    Ok(body["data"].clone())
}

fn request(f: &Fixture, row: &Value) -> Value {
    json!({"classroomId":f.class, "semesterId":f.semester, "version":row["version"],
        "hasOtherAssignment":row["hasOtherAssignment"]})
}

async fn remove(f: &Fixture, id: Uuid, body: &Value, expected: bool) -> TestResult {
    let (status, result) = f
        .app
        .internal(Method::POST, &remove_path(id), Some(body.clone()))
        .await?;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["data"], json!({"removed":expected}), "{body}");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn both_operations_reject_a_delete_permission_without_a_service_token(
    pool: PgPool,
) -> TestResult {
    let f = setup(&pool).await?;
    let id = assignment(&pool, &f).await?;
    let body = request(&f, &json!({"version":"1", "hasOtherAssignment":false}));
    for (method, path, payload) in [
        (Method::POST, remove_path(id), Some(body)),
        (Method::GET, list_path(&f), None),
    ] {
        let (status, _) = f.app.bearer(method, &path, "admin", payload).await?;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{path}");
    }
    Ok(())
}

async fn teacher(f: &Fixture, id: Uuid) {
    let user_id = Uuid::new_v4();
    f.app
        .employee_lookup
        .insert(EmployeeRef {
            id,
            user_id,
            nip: None,
        })
        .await;
    f.app
        .profile_lookup
        .insert(NameProfile {
            avatar_storage_key: None,
            user_id,
            username: "teacher".to_owned(),
            is_active: true,
            name: "Ali".to_owned(),
        })
        .await;
}

async fn excluded_assignments(pool: &PgPool, f: &Fixture) -> TestResult {
    let other = other_semester(pool, f).await?;
    let scheduled = assignment(pool, f).await?;
    schedule(pool, scheduled).await?;
    let deleted = assignment(pool, f).await?;
    let elsewhere = assignment(pool, f).await?;
    sqlx::query("UPDATE teaching_assignments SET deleted_at = now() WHERE id = $1")
        .bind(deleted)
        .execute(pool)
        .await?;
    sqlx::query("UPDATE teaching_assignments SET semester_id = $2 WHERE id = $1")
        .bind(elsewhere)
        .bind(other)
        .execute(pool)
        .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn list_only_unscheduled_assignments_in_one_semester_with_batched_names(
    pool: PgPool,
) -> TestResult {
    let f = setup(&pool).await?;
    let first = assignment(&pool, &f).await?;
    let second = assignment(&pool, &f).await?;
    excluded_assignments(&pool, &f).await?;
    let employee: Uuid =
        sqlx::query_scalar("SELECT employee_id FROM teaching_assignments WHERE id = $1")
            .bind(first)
            .fetch_one(&pool)
            .await?;
    teacher(&f, employee).await;
    let rows = list(&f).await?;
    let rows = rows.as_array().ok_or("expected assignments")?;
    assert_eq!(rows.len(), 2);
    let row = rows
        .iter()
        .find(|r| r["id"] == json!(first))
        .ok_or("teacher missing")?;
    assert!(row["version"].as_str().is_some_and(|v| !v.is_empty()));
    assert_eq!(
        row,
        &json!({
            "id":first, "classroomId":f.class, "subjectId":f.subject,
            "semesterId":f.semester, "teacherName":"Ali", "classroomCode":"VII A",
            "subjectName":"Fisika", "version":row["version"], "hasOtherAssignment":true
        })
    );
    assert!(
        rows.iter()
            .any(|r| r["id"] == json!(second) && r["teacherName"] == "-")
    );
    assert_eq!(f.app.employee_lookup.call_count(), 1);
    assert_eq!(f.app.profile_lookup.call_count(), 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn missing_wrong_scope_stale_and_publicly_deleted_are_refusals(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    let id = assignment(&pool, &f).await?;
    let original = request(&f, &list(&f).await?[0]);
    remove(&f, Uuid::new_v4(), &original, false).await?;
    for key in ["classroomId", "semesterId"] {
        let mut wrong = original.clone();
        wrong[key] = json!(Uuid::new_v4());
        remove(&f, id, &wrong, false).await?;
    }
    sqlx::query("UPDATE teaching_assignments SET employee_id = gen_random_uuid() WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;
    remove(&f, id, &original, false).await?;
    let changed = request(&f, &list(&f).await?[0]);
    assert_ne!(changed["version"], original["version"]);
    sqlx::query("UPDATE semesters SET start_date = DATE '2999-01-01' WHERE id = $1")
        .bind(f.semester)
        .execute(&pool)
        .await?;
    let path = format!("/teaching-assignments/{id}");
    let (status, _) = f.app.bearer(Method::DELETE, &path, "admin", None).await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    remove(&f, id, &changed, false).await
}

#[sqlx::test(migrations = "./migrations")]
async fn peer_guard_includes_scheduled_teachers_and_rejects_changes(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    let id = assignment(&pool, &f).await?;
    let alone = request(&f, &list(&f).await?[0]);
    assert_eq!(alone["hasOtherAssignment"], false);
    let peer = assignment(&pool, &f).await?;
    schedule(&pool, peer).await?;
    remove(&f, id, &alone, false).await?;
    let together = request(&f, &list(&f).await?[0]);
    assert_eq!(together["hasOtherAssignment"], true);
    archive_schedule(&pool).await?;
    sqlx::query("UPDATE teaching_assignments SET deleted_at = now() WHERE id = $1")
        .bind(peer)
        .execute(&pool)
        .await?;
    remove(&f, id, &together, false).await?;
    let current = request(&f, &list(&f).await?[0]);
    assert_eq!(current["hasOtherAssignment"], false);
    assert_ne!(current["version"], alone["version"]);
    remove(&f, id, &alone, false).await?;
    remove(&f, id, &current, true).await
}

#[sqlx::test(migrations = "./migrations")]
async fn two_removals_relying_on_each_other_leave_one_teacher(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    let first = assignment(&pool, &f).await?;
    let second = assignment(&pool, &f).await?;
    let rows = list(&f).await?;
    let post = |id: Uuid, row: &Value| {
        let path = remove_path(id);
        let body = request(&f, row);
        let app = &f.app;
        async move { app.internal(Method::POST, &path, Some(body)).await }
    };
    let (left, right) = tokio::join!(
        post(first.min(second), &rows[0]),
        post(first.max(second), &rows[1])
    );
    let (left_status, left) = left?;
    let (right_status, right) = right?;
    assert_eq!(
        (left_status, right_status),
        (StatusCode::OK, StatusCode::OK)
    );
    let left = left["data"]["removed"]
        .as_bool()
        .ok_or("first result missing")?;
    let right = right["data"]["removed"]
        .as_bool()
        .ok_or("second result missing")?;
    assert_ne!(left, right);
    let remaining = list(&f).await?;
    assert_eq!(remaining.as_array().ok_or("missing assignments")?.len(), 1);
    assert_eq!(remaining[0]["hasOtherAssignment"], false);
    Ok(())
}

async fn archive_schedule(pool: &PgPool) -> TestResult {
    sqlx::query("UPDATE schedules SET deleted_at = now() WHERE deleted_at IS NULL")
        .execute(pool)
        .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn removal_rechecks_after_the_schedule_lock_and_invalidates_delayed_requests(
    pool: PgPool,
) -> TestResult {
    let f = setup(&pool).await?;
    let id = assignment(&pool, &f).await?;
    schedule(&pool, id).await?;
    archive_schedule(&pool).await?;
    let original = request(&f, &list(&f).await?[0]);
    let mut writer = pool.begin().await?;
    sqlx::query("SELECT id FROM teaching_assignments WHERE id = $1 FOR SHARE")
        .bind(id)
        .execute(&mut *writer)
        .await?;
    sqlx::query("UPDATE schedules SET deleted_at = NULL WHERE teaching_assignment_id = $1")
        .bind(id)
        .execute(&mut *writer)
        .await?;
    let commit = async {
        loop {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_locks WHERE NOT granted
                 AND pg_backend_pid() = ANY(pg_blocking_pids(pid)))",
            )
            .fetch_one(&mut *writer)
            .await?;
            if waiting {
                return writer.commit().await;
            }
            tokio::task::yield_now().await;
        }
    };
    let (response, committed) = tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(remove(&f, id, &original, false), commit)
    })
    .await?;
    committed?;
    response?;
    assert_eq!(list(&f).await?, json!([]));
    archive_schedule(&pool).await?;
    remove(&f, id, &original, false).await?;
    let current = request(&f, &list(&f).await?[0]);
    assert_ne!(current["version"], original["version"]);
    remove(&f, id, &current, true).await
}

async fn remove_with_older_archive(
    pool: &PgPool,
    f: &Fixture,
) -> Result<(Uuid, Uuid, Uuid), Box<dyn std::error::Error>> {
    let id = assignment(pool, f).await?;
    let (older, employee): (Uuid, Uuid) = sqlx::query_as(
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id, deleted_at)
         SELECT employee_id, classroom_id, subject_id, semester_id, now() - INTERVAL '1 day'
         FROM teaching_assignments WHERE id = $1 RETURNING id, employee_id",
    ).bind(id).fetch_one(pool).await?;
    let body = request(f, &list(f).await?[0]);
    remove(f, id, &body, true).await?;
    remove(f, id, &body, true).await?;
    assert_eq!(list(f).await?, json!([]));
    Ok((id, older, employee))
}

#[sqlx::test(migrations = "./migrations")]
async fn creating_after_empty_removal_skips_even_older_archives(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    f.app
        .identity
        .grant("creator", &["teaching-assignments.create"])
        .await;
    let (id, older, employee) = remove_with_older_archive(&pool, &f).await?;
    let input = json!({"employeeId":employee, "classroomIds":[f.class], "subjectId":f.subject, "semesterId":f.semester});
    let (status, body) = f
        .app
        .bearer(
            Method::POST,
            "/teaching-assignments",
            "creator",
            Some(input),
        )
        .await?;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let fresh: Uuid = serde_json::from_value(body["data"]["created"][0]["id"].clone())?;
    assert!(![id, older].contains(&fresh));
    assert_eq!(list(&f).await?[0]["id"], json!(fresh));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn timetable_seed_restores_only_ordinary_deletes(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    sqlx::query("UPDATE semesters SET is_active = true WHERE id = $1")
        .bind(f.semester)
        .execute(&pool)
        .await?;
    let (id, older, employee) = remove_with_older_archive(&pool, &f).await?;
    timetable::run(&pool, &[employee]).await?;
    let fresh: Uuid = serde_json::from_value(list(&f).await?[0]["id"].clone())?;
    assert!(![id, older].contains(&fresh));
    sqlx::query("UPDATE teaching_assignments SET deleted_at = now() WHERE id = $1")
        .bind(fresh)
        .execute(&pool)
        .await?;
    timetable::run(&pool, &[employee]).await?;
    assert_eq!(list(&f).await?[0]["id"], json!(fresh));
    Ok(())
}
