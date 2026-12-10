mod common;
#[path = "attendance_http_tests/helpers.rs"]
mod helpers;

use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::time::Duration;

use assessment_service::openapi::build_openapi_document;
use assessment_service::platform::academic_lookup::ScheduleRef;
use assessment_service::platform::presence_lookup::{GateSuggestion, PresenceDayStatus};
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use common::{MockIdentityPort, TestResult};
use helpers::{
    AttendanceWorld, PRESENCE_FAIL_500, PRESENCE_TIMEOUT, TestCtx, del, get, insert_attendance_row,
    make_assignment, make_enrollment, patch, post, setup_app,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const ALL_ATTENDANCE_PERMS: &[&str] = &[
    "attendances.read",
    "attendances.manage",
    "attendances.update",
    "attendances.delete",
];

const EXPECTED_OPENAPI_OPS: [(&str, &str); 10] = [
    ("/paths/~1attendances/get", "GET /attendances"),
    ("/paths/~1attendances/post", "POST /attendances"),
    ("/paths/~1attendances~1me/get", "GET /attendances/me"),
    ("/paths/~1attendances~1recap/get", "GET /attendances/recap"),
    (
        "/paths/~1attendances~1recap~1trend/get",
        "GET /attendances/recap/trend",
    ),
    (
        "/paths/~1attendances~1suggestions/get",
        "GET /attendances/suggestions",
    ),
    ("/paths/~1attendances~1{id}/get", "GET /attendances/{id}"),
    (
        "/paths/~1attendances~1{id}/patch",
        "PATCH /attendances/{id}",
    ),
    (
        "/paths/~1attendances~1{id}/delete",
        "DELETE /attendances/{id}",
    ),
    ("/paths/~1attendances~1bulk/post", "POST /attendances/bulk"),
];

#[test]
fn openapi_registers_all_10_attendance_operations() -> TestResult {
    let doc = build_openapi_document();
    let json = serde_json::to_value(&doc)?;
    for (pointer, label) in EXPECTED_OPENAPI_OPS {
        assert!(json.pointer(pointer).is_some(), "missing {label}");
    }
    Ok(())
}

struct CrudFixture {
    enr_active: Uuid,
    enr_inactive: Uuid,
    sched_id: Uuid,
}

fn build_crud_world(
    cls: Uuid,
    sem: Uuid,
    sched_id: Uuid,
    enr_active: Uuid,
    enr_inactive: Uuid,
) -> AttendanceWorld {
    let ta_id = Uuid::new_v4();
    let mut world = AttendanceWorld::default();
    world.schedules.insert(
        sched_id,
        ScheduleRef {
            id: sched_id,
            teaching_assignment_id: ta_id,
            time_slot_id: Uuid::new_v4(),
        },
    );
    world
        .assignments
        .insert(ta_id, make_assignment(ta_id, cls, sem));
    world.enrollments.insert(
        enr_active,
        make_enrollment(
            enr_active,
            Uuid::new_v4(),
            cls,
            sem,
            Some(Uuid::new_v4()),
            "Ahmad Fauzi",
            "ACTIVE",
        ),
    );
    world.enrollments.insert(
        enr_inactive,
        make_enrollment(
            enr_inactive,
            Uuid::new_v4(),
            cls,
            sem,
            Some(Uuid::new_v4()),
            "Nonaktif",
            "INACTIVE",
        ),
    );
    world
}

async fn setup_crud_fixture(
    pool: PgPool,
) -> Result<(TestCtx, CrudFixture), Box<dyn std::error::Error>> {
    let (cls, sem, sched_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (enr_active, enr_inactive) = (Uuid::new_v4(), Uuid::new_v4());
    let world = build_crud_world(cls, sem, sched_id, enr_active, enr_inactive);
    let identity = MockIdentityPort::new()
        .with_user("staff", Uuid::new_v4(), ALL_ATTENDANCE_PERMS)
        .with_user("no-perm", Uuid::new_v4(), &["student-scores.read"]);
    let ctx = setup_app(pool, world, identity, None).await?;
    Ok((
        ctx,
        CrudFixture {
            enr_active,
            enr_inactive,
            sched_id,
        },
    ))
}

async fn verify_crud_auth_and_validation(ctx: &TestCtx, fx: &CrudFixture) -> TestResult {
    let payload = json!({
        "enrollmentId": fx.enr_active,
        "date": "2026-08-10",
        "status": "PRESENT"
    });
    assert_eq!(
        post(ctx, "/attendances", None, payload.clone()).await?.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        post(ctx, "/attendances", Some("no-perm"), payload).await?.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        get(ctx, "/attendances", Some("no-perm")).await?.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        post(
            ctx,
            "/attendances",
            Some("staff"),
            json!({ "enrollmentId": fx.enr_inactive, "date": "2026-08-10", "status": "PRESENT" })
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        post(
            ctx,
            "/attendances",
            Some("staff"),
            json!({ "enrollmentId": fx.enr_active, "date": "not-a-date", "status": "PRESENT" })
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    Ok(())
}

async fn verify_scheduled_create_and_detail(
    ctx: &TestCtx,
    fx: &CrudFixture,
) -> Result<String, Box<dyn std::error::Error>> {
    let payload = json!({
        "enrollmentId": fx.enr_active,
        "scheduleId": fx.sched_id,
        "date": "2026-08-10",
        "status": "PRESENT",
        "note": "Hadir tepat waktu"
    });
    let (st1, created) = post(ctx, "/attendances", Some("staff"), payload.clone()).await?;
    assert_eq!(st1, StatusCode::CREATED);
    assert_eq!(created["statusCode"], 201);
    let id = created["data"]["id"]
        .as_str()
        .ok_or("missing id")?
        .to_owned();
    assert_eq!(created["data"]["scheduleId"], fx.sched_id.to_string());
    assert_eq!(created["data"]["status"], "PRESENT");
    assert_eq!(created["data"]["note"], "Hadir tepat waktu");
    assert_eq!(
        post(ctx, "/attendances", Some("staff"), payload).await?.0,
        StatusCode::CONFLICT
    );
    let (st_get, detail) = get(ctx, &format!("/attendances/{id}"), Some("staff")).await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(
        detail["data"]["enrollment"]["student"]["user"]["profile"]["name"],
        "Ahmad Fauzi"
    );
    assert_eq!(
        detail["data"]["schedule"]["teachingAssignment"]["subject"]["name"],
        "Matematika"
    );
    Ok(id)
}

async fn verify_scheduled_patch(ctx: &TestCtx, id: &str) -> TestResult {
    let path = format!("/attendances/{id}");
    let (st_p1, p1) = patch(ctx, &path, Some("staff"), json!({ "status": "LATE" })).await?;
    assert_eq!(st_p1, StatusCode::OK);
    assert_eq!(p1["data"]["status"], "LATE");
    assert_eq!(p1["data"]["note"], "Hadir tepat waktu");

    let (st_p2, p2) = patch(ctx, &path, Some("staff"), json!({ "note": null })).await?;
    assert_eq!(st_p2, StatusCode::OK);
    assert!(p2["data"]["note"].is_null());
    Ok(())
}

async fn verify_scheduled_delete(ctx: &TestCtx, id: &str) -> TestResult {
    let path = format!("/attendances/{id}");
    assert_eq!(
        del(ctx, &path, Some("staff")).await?.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        get(ctx, &path, Some("staff")).await?.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        patch(ctx, &path, Some("staff"), json!({ "status": "PRESENT" }))
            .await?
            .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        del(ctx, &path, Some("staff")).await?.0,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

async fn verify_scheduled_restore(ctx: &TestCtx, fx: &CrudFixture, id: &str) -> TestResult {
    let (st_r, restored) = post(
        ctx,
        "/attendances",
        Some("staff"),
        json!({
            "enrollmentId": fx.enr_active,
            "scheduleId": fx.sched_id,
            "date": "2026-08-10",
            "status": "SICK",
            "note": "Surat dokter"
        }),
    )
    .await?;
    assert_eq!(st_r, StatusCode::CREATED);
    assert_eq!(restored["data"]["id"], id);
    assert_eq!(restored["data"]["status"], "SICK");
    assert_eq!(restored["data"]["note"], "Surat dokter");
    Ok(())
}

async fn verify_null_schedule_duplicate_and_restore(ctx: &TestCtx, fx: &CrudFixture) -> TestResult {
    let payload = json!({
        "enrollmentId": fx.enr_active,
        "date": "2026-08-11",
        "status": "PRESENT",
        "note": "Harian"
    });
    let (st1, created) = post(ctx, "/attendances", Some("staff"), payload.clone()).await?;
    assert_eq!(st1, StatusCode::CREATED);
    let id = created["data"]["id"].as_str().ok_or("missing id")?;
    assert!(created["data"]["scheduleId"].is_null());
    assert_eq!(
        post(ctx, "/attendances", Some("staff"), payload).await?.0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        del(ctx, &format!("/attendances/{id}"), Some("staff"))
            .await?
            .0,
        StatusCode::NO_CONTENT
    );
    let (st2, restored) = post(
        ctx,
        "/attendances",
        Some("staff"),
        json!({
            "enrollmentId": fx.enr_active,
            "date": "2026-08-11",
            "status": "EXCUSED",
            "note": "Izin keluarga"
        }),
    )
    .await?;
    assert_eq!(st2, StatusCode::CREATED);
    assert_eq!(restored["data"]["id"], id);
    assert_eq!(restored["data"]["status"], "EXCUSED");
    assert_eq!(restored["data"]["note"], "Izin keluarga");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn attendance_crud_duplicate_and_soft_delete_restore_for_both_schedule_variants(
    pool: PgPool,
) -> TestResult {
    let (ctx, fx) = setup_crud_fixture(pool).await?;
    verify_crud_auth_and_validation(&ctx, &fx).await?;
    let scheduled_id = verify_scheduled_create_and_detail(&ctx, &fx).await?;
    verify_scheduled_patch(&ctx, &scheduled_id).await?;
    verify_scheduled_delete(&ctx, &scheduled_id).await?;
    verify_scheduled_restore(&ctx, &fx, &scheduled_id).await?;
    verify_null_schedule_duplicate_and_restore(&ctx, &fx).await
}

struct ListFixture {
    cls_1: Uuid,
    sem_1: Uuid,
    enr_1: Uuid,
    enr_2: Uuid,
    sched_1: Uuid,
    id_low: Uuid,
    id_high: Uuid,
    id_latest: Uuid,
}

fn build_list_world(
    cls_1: Uuid,
    sem_1: Uuid,
    enr_1: Uuid,
    enr_2: Uuid,
    sched_1: Uuid,
    user_1: Uuid,
) -> AttendanceWorld {
    let (cls_2, stu_1, stu_2, ta_1) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let mut world = AttendanceWorld::default();
    world.schedules.insert(
        sched_1,
        ScheduleRef {
            id: sched_1,
            teaching_assignment_id: ta_1,
            time_slot_id: Uuid::new_v4(),
        },
    );
    world
        .assignments
        .insert(ta_1, make_assignment(ta_1, cls_1, sem_1));
    world.enrollments.insert(
        enr_1,
        make_enrollment(enr_1, stu_1, cls_1, sem_1, Some(user_1), "Ahmad", "ACTIVE"),
    );
    world.enrollments.insert(
        enr_2,
        make_enrollment(
            enr_2,
            stu_2,
            cls_2,
            sem_1,
            Some(Uuid::new_v4()),
            "Zaid",
            "ACTIVE",
        ),
    );
    world.student_by_user.insert(user_1, stu_1);
    world
}

async fn seed_list_rows(
    pool: &PgPool,
    enr_1: Uuid,
    enr_2: Uuid,
    sched_1: Uuid,
) -> Result<(Uuid, Uuid, Uuid), Box<dyn std::error::Error>> {
    let id_low = Uuid::parse_str("00000000-0000-0000-0000-000000000001")?;
    let id_high = Uuid::parse_str("00000000-0000-0000-0000-000000000002")?;
    let id_latest = Uuid::parse_str("00000000-0000-0000-0000-000000000003")?;
    insert_attendance_row(pool, id_high, enr_1, None, "2026-08-10", "LATE", false).await?;
    insert_attendance_row(
        pool,
        id_low,
        enr_1,
        Some(sched_1),
        "2026-08-10",
        "PRESENT",
        false,
    )
    .await?;
    insert_attendance_row(pool, id_latest, enr_2, None, "2026-08-12", "ABSENT", false).await?;
    insert_attendance_row(
        pool,
        Uuid::new_v4(),
        enr_1,
        None,
        "2026-08-09",
        "SICK",
        true,
    )
    .await?;
    Ok((id_low, id_high, id_latest))
}

async fn setup_list_fixture(
    pool: PgPool,
) -> Result<(TestCtx, ListFixture), Box<dyn std::error::Error>> {
    let (cls_1, sem_1, enr_1, enr_2) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let (sched_1, user_1, user_non_stu) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let world = build_list_world(cls_1, sem_1, enr_1, enr_2, sched_1, user_1);
    let identity = MockIdentityPort::new()
        .with_user("reader", Uuid::new_v4(), &["attendances.read"])
        .with_user("student-1", user_1, &["attendances.read-own"])
        .with_user("non-student", user_non_stu, &["attendances.read-own"]);
    let ctx = setup_app(pool, world, identity, None).await?;
    let (id_low, id_high, id_latest) = seed_list_rows(&ctx.pool, enr_1, enr_2, sched_1).await?;
    Ok((
        ctx,
        ListFixture {
            cls_1,
            sem_1,
            enr_1,
            enr_2,
            sched_1,
            id_low,
            id_high,
            id_latest,
        },
    ))
}

#[sqlx::test(migrations = "./migrations")]
async fn attendance_list_filtering_tie_breaker_and_me_isolation(pool: PgPool) -> TestResult {
    let (ctx, fx) = setup_list_fixture(pool).await?;
    assert_eq!(
        get(&ctx, "/attendances?date=invalid", Some("reader"))
            .await?
            .0,
        StatusCode::BAD_REQUEST
    );
    let (st, all) = get(&ctx, "/attendances?page=1&limit=10", Some("reader")).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(all["meta"], json!({ "total": 3, "page": 1, "limit": 10 }));
    let ids: Vec<&str> = all["data"]
        .as_array()
        .ok_or("data array")?
        .iter()
        .filter_map(|r| r["id"].as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            fx.id_latest.to_string(),
            fx.id_low.to_string(),
            fx.id_high.to_string()
        ]
    );
    let (_, filtered) = get(
        &ctx,
        &format!(
            "/attendances?classroomId={}&semesterId={}&scheduleId={}&status=PRESENT&date=2026-08-10",
            fx.cls_1, fx.sem_1, fx.sched_1
        ),
        Some("reader"),
    )
    .await?;
    assert_eq!(filtered["meta"]["total"], 1);
    assert_eq!(filtered["data"][0]["id"], fx.id_low.to_string());
    verify_me_isolation(&ctx, &fx).await
}

async fn verify_me_isolation(ctx: &TestCtx, fx: &ListFixture) -> TestResult {
    assert_eq!(
        get(ctx, "/attendances/me", Some("reader")).await?.0,
        StatusCode::FORBIDDEN
    );
    let (st_me, mine) = get(ctx, "/attendances/me", Some("student-1")).await?;
    assert_eq!(st_me, StatusCode::OK);
    assert_eq!(mine["meta"]["total"], 2);
    let my_enrs: HashSet<&str> = mine["data"]
        .as_array()
        .ok_or("mine array")?
        .iter()
        .filter_map(|r| r["enrollmentId"].as_str())
        .collect();
    assert_eq!(my_enrs, HashSet::from([fx.enr_1.to_string().as_str()]));
    let (st_leak, leak) = get(
        ctx,
        &format!("/attendances/me?enrollmentId={}", fx.enr_2),
        Some("student-1"),
    )
    .await?;
    assert_eq!(st_leak, StatusCode::OK);
    assert_eq!(leak["meta"]["total"], 0);
    assert_eq!(leak["data"], json!([]));
    let (st_ns, ns) = get(ctx, "/attendances/me", Some("non-student")).await?;
    assert_eq!(st_ns, StatusCode::OK);
    assert_eq!(ns["meta"]["total"], 0);
    Ok(())
}

async fn verify_bulk_rejections(ctx: &TestCtx, enr_1: Uuid, enr_inactive: Uuid) -> TestResult {
    assert_eq!(
        post(
            ctx,
            "/attendances/bulk",
            Some("reader"),
            json!({ "date": "2026-08-15", "records": [{ "enrollmentId": enr_1, "status": "PRESENT" }] })
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );
    for body in [
        json!({ "date": "2026-08-15", "records": [] }),
        json!({ "date": "bad-date", "records": [{ "enrollmentId": enr_1, "status": "PRESENT" }] }),
        json!({
            "date": "2026-08-15",
            "records": [
                { "enrollmentId": enr_1, "status": "PRESENT" },
                { "enrollmentId": enr_1, "status": "LATE" }
            ]
        }),
        json!({
            "date": "2026-08-15",
            "records": [
                { "enrollmentId": enr_1, "status": "PRESENT" },
                { "enrollmentId": enr_inactive, "status": "SICK" }
            ]
        }),
    ] {
        assert_eq!(
            post(ctx, "/attendances/bulk", Some("manager"), body)
                .await?
                .0,
            StatusCode::BAD_REQUEST
        );
    }
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM attendances")
        .fetch_one(&ctx.pool)
        .await?;
    assert_eq!(count, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn attendance_bulk_upsert_atomic_validation_and_null_schedule_upsert(
    pool: PgPool,
) -> TestResult {
    let (cls, sem, sched) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (enr_1, enr_2, enr_inactive) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let mut world = AttendanceWorld::default();
    for (id, st) in [
        (enr_1, "ACTIVE"),
        (enr_2, "ACTIVE"),
        (enr_inactive, "INACTIVE"),
    ] {
        world.enrollments.insert(
            id,
            make_enrollment(
                id,
                Uuid::new_v4(),
                cls,
                sem,
                Some(Uuid::new_v4()),
                "Santri",
                st,
            ),
        );
    }
    let identity = MockIdentityPort::new()
        .with_user("manager", Uuid::new_v4(), &["attendances.manage"])
        .with_user("reader", Uuid::new_v4(), &["attendances.read"]);
    let ctx = setup_app(pool, world, identity, None).await?;
    verify_bulk_rejections(&ctx, enr_1, enr_inactive).await?;
    verify_bulk_null_schedule_upserts(&ctx, enr_1, enr_2).await?;
    verify_bulk_db_state_and_scheduled_upsert(&ctx, enr_1, sched).await
}

async fn verify_bulk_null_schedule_upserts(ctx: &TestCtx, enr_1: Uuid, enr_2: Uuid) -> TestResult {
    insert_attendance_row(
        &ctx.pool,
        Uuid::new_v4(),
        enr_2,
        None,
        "2026-08-15",
        "ABSENT",
        true,
    )
    .await?;
    let (st1, res1) = post(
        ctx,
        "/attendances/bulk",
        Some("manager"),
        json!({
            "date": "2026-08-15",
            "records": [
                { "enrollmentId": enr_1, "status": "PRESENT", "note": "Awal" },
                { "enrollmentId": enr_2, "status": "LATE", "note": "Dipulihkan" }
            ]
        }),
    )
    .await?;
    assert_eq!(
        (st1, res1["data"]["saved"].as_i64()),
        (StatusCode::CREATED, Some(2))
    );
    let (st2, res2) = post(
        ctx,
        "/attendances/bulk",
        Some("manager"),
        json!({
            "date": "2026-08-15",
            "records": [
                { "enrollmentId": enr_1, "status": "SICK" },
                { "enrollmentId": enr_2, "status": "PRESENT", "note": null }
            ]
        }),
    )
    .await?;
    assert_eq!(
        (st2, res2["data"]["saved"].as_i64()),
        (StatusCode::CREATED, Some(2))
    );
    Ok(())
}

async fn verify_bulk_db_state_and_scheduled_upsert(
    ctx: &TestCtx,
    enr_1: Uuid,
    sched: Uuid,
) -> TestResult {
    let (active_null,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM attendances WHERE schedule_id IS NULL AND deleted_at IS NULL",
    )
    .fetch_one(&ctx.pool)
    .await?;
    assert_eq!(active_null, 2);
    let (e1_status, e1_note): (String, Option<String>) = sqlx::query_as(
        "SELECT status, note FROM attendances WHERE enrollment_id = $1 AND schedule_id IS NULL",
    )
    .bind(enr_1)
    .fetch_one(&ctx.pool)
    .await?;
    assert_eq!(
        (e1_status.as_str(), e1_note.as_deref()),
        ("SICK", Some("Awal"))
    );
    let (st3, res3) = post(
        ctx,
        "/attendances/bulk",
        Some("manager"),
        json!({
            "date": "2026-08-15",
            "scheduleId": sched,
            "records": [{ "enrollmentId": enr_1, "status": "EXCUSED" }]
        }),
    )
    .await?;
    assert_eq!(
        (st3, res3["data"]["saved"].as_i64()),
        (StatusCode::CREATED, Some(1))
    );
    Ok(())
}

async fn seed_recap_trend_rows(pool: &PgPool, enr_1: Uuid, enr_2: Uuid) -> TestResult {
    let seeds = [
        (enr_1, "2025-12-10", "PRESENT", false),
        (enr_1, "2026-01-15", "LATE", false),
        (enr_1, "2026-05-05", "SICK", false),
        (enr_1, "2026-05-06", "ABSENT", true),
        (enr_2, "2026-05-05", "PRESENT", false),
        (enr_2, "2026-08-12", "EXCUSED", false),
        (enr_2, "2026-10-03", "LATE", false),
    ];
    for (enr, date, status, deleted) in seeds {
        insert_attendance_row(pool, Uuid::new_v4(), enr, None, date, status, deleted).await?;
    }
    Ok(())
}

async fn verify_recap_whole_semester(
    ctx: &TestCtx,
    cls: Uuid,
    sem: Uuid,
    enr_1: Uuid,
) -> TestResult {
    let (st, recap) = get(
        ctx,
        &format!("/attendances/recap?classroomId={cls}&semesterId={sem}"),
        Some("reader"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let items = recap["data"].as_array().ok_or("recap array")?;
    assert_eq!(items.len(), 2);
    let first_student = items
        .iter()
        .find(|r| r["enrollmentId"] == enr_1.to_string())
        .ok_or("enr_1 recap")?;
    assert_eq!(first_student["studentName"], "Aisyah");
    assert_eq!(
        (
            first_student["PRESENT"].as_i64(),
            first_student["LATE"].as_i64(),
            first_student["SICK"].as_i64(),
            first_student["total"].as_i64()
        ),
        (Some(1), Some(1), Some(1), Some(3))
    );
    assert_eq!(first_student["percentage"], 66.7);
    Ok(())
}

async fn verify_recap_monthly_and_invalid(
    ctx: &TestCtx,
    cls: Uuid,
    sem: Uuid,
    enr_1: Uuid,
) -> TestResult {
    let (st_may, may) = get(
        ctx,
        &format!("/attendances/recap?classroomId={cls}&semesterId={sem}&month=5&year=2026"),
        Some("reader"),
    )
    .await?;
    assert_eq!(st_may, StatusCode::OK);
    let may_entry = may["data"]
        .as_array()
        .ok_or("may array")?
        .iter()
        .find(|r| r["enrollmentId"] == enr_1.to_string())
        .ok_or("may enr_1")?;
    assert_eq!(
        (may_entry["SICK"].as_i64(), may_entry["percentage"].as_f64()),
        (Some(1), Some(0.0))
    );
    assert_eq!(
        get(
            ctx,
            &format!("/attendances/recap?classroomId={cls}&semesterId={sem}&month=13&year=2026"),
            Some("reader"),
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    Ok(())
}

async fn verify_trend_series(ctx: &TestCtx, cls: Uuid, sem: Uuid) -> TestResult {
    let (st_trend, trend) = get(
        ctx,
        &format!("/attendances/recap/trend?classroomId={cls}&semesterId={sem}"),
        Some("reader"),
    )
    .await?;
    assert_eq!(st_trend, StatusCode::OK);
    let points = trend["data"].as_array().ok_or("trend array")?;
    let labels: Vec<&str> = points
        .iter()
        .filter_map(|p| p["monthLabel"].as_str())
        .collect();
    assert_eq!(
        labels,
        vec!["Des 2025", "Jan 2026", "Mei 2026", "Agu 2026", "Okt 2026"]
    );
    assert_eq!(
        (points[0]["year"].as_i64(), points[0]["month"].as_i64()),
        (Some(2025), Some(12))
    );
    assert_eq!(
        (points[1]["LATE"].as_i64(), points[1]["percentage"].as_f64()),
        (Some(1), Some(100.0))
    );
    assert_eq!(
        (
            points[2]["PRESENT"].as_i64(),
            points[2]["percentage"].as_f64()
        ),
        (Some(1), Some(50.0))
    );
    assert_eq!(
        (
            points[3]["EXCUSED"].as_i64(),
            points[3]["percentage"].as_f64()
        ),
        (Some(1), Some(0.0))
    );
    assert_eq!(
        (points[4]["LATE"].as_i64(), points[4]["percentage"].as_f64()),
        (Some(1), Some(100.0))
    );
    Ok(())
}

async fn verify_empty_classroom_reports(ctx: &TestCtx, sem: Uuid) -> TestResult {
    let empty_cls = Uuid::new_v4();
    let (recap_status, recap_body) = get(
        ctx,
        &format!("/attendances/recap?classroomId={empty_cls}&semesterId={sem}"),
        Some("reader"),
    )
    .await?;
    let (trend_status, trend_body) = get(
        ctx,
        &format!("/attendances/recap/trend?classroomId={empty_cls}&semesterId={sem}"),
        Some("reader"),
    )
    .await?;
    assert_eq!(
        (recap_status, &recap_body["data"]),
        (StatusCode::OK, &json!([]))
    );
    assert_eq!(
        (trend_status, &trend_body["data"]),
        (StatusCode::OK, &json!([]))
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn attendance_recap_and_trend_count_late_as_present_with_indonesian_months(
    pool: PgPool,
) -> TestResult {
    let (cls, sem) = (Uuid::new_v4(), Uuid::new_v4());
    let (enr_1, enr_2, enr_empty) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let mut world = AttendanceWorld::default();
    for (id, name) in [
        (enr_1, "Aisyah"),
        (enr_2, "Bilal"),
        (enr_empty, "Belum Diabsen"),
    ] {
        world.enrollments.insert(
            id,
            make_enrollment(id, Uuid::new_v4(), cls, sem, None, name, "ACTIVE"),
        );
    }
    let identity =
        MockIdentityPort::new().with_user("reader", Uuid::new_v4(), &["attendances.read"]);
    let ctx = setup_app(pool, world, identity, None).await?;
    seed_recap_trend_rows(&ctx.pool, enr_1, enr_2).await?;
    verify_recap_whole_semester(&ctx, cls, sem, enr_1).await?;
    verify_recap_monthly_and_invalid(&ctx, cls, sem, enr_1).await?;
    verify_trend_series(&ctx, cls, sem).await?;
    verify_empty_classroom_reports(&ctx, sem).await
}

struct SuggestionsFixture {
    cls: Uuid,
    sem: Uuid,
    enr_present: Uuid,
    enr_late: Uuid,
    expected_unscanned: HashSet<String>,
    all_linked: HashSet<String>,
}

fn gate_row(
    user_id: Uuid,
    status: PresenceDayStatus,
    t_present: DateTime<Utc>,
    t_late: DateTime<Utc>,
) -> GateSuggestion {
    let check_in_at = match status {
        PresenceDayStatus::Present => Some(t_present),
        PresenceDayStatus::Late => Some(t_late),
        _ => None,
    };
    GateSuggestion {
        user_id,
        status,
        check_in_at,
        late_minutes: if status == PresenceDayStatus::Late {
            15
        } else {
            0
        },
    }
}

const GATE_STATUSES: [Option<PresenceDayStatus>; 7] = [
    Some(PresenceDayStatus::Present),
    Some(PresenceDayStatus::Late),
    Some(PresenceDayStatus::Absent),
    Some(PresenceDayStatus::OnLeave),
    Some(PresenceDayStatus::OfficialDuty),
    Some(PresenceDayStatus::Holiday),
    None,
];

fn seed_linked_suggestions(
    world: &mut AttendanceWorld,
    cls: Uuid,
    sem: Uuid,
    t_present: DateTime<Utc>,
    t_late: DateTime<Utc>,
) -> Vec<Uuid> {
    let mut enr_ids = Vec::with_capacity(GATE_STATUSES.len());
    for status in GATE_STATUSES {
        let (enr_id, user_id) = (Uuid::new_v4(), Uuid::new_v4());
        enr_ids.push(enr_id);
        world.enrollments.insert(
            enr_id,
            make_enrollment(
                enr_id,
                Uuid::new_v4(),
                cls,
                sem,
                Some(user_id),
                "Santri",
                "ACTIVE",
            ),
        );
        if let Some(st) = status {
            world
                .gate_rows
                .push(gate_row(user_id, st, t_present, t_late));
        }
    }
    enr_ids
}

fn build_suggestions_world()
-> Result<(AttendanceWorld, SuggestionsFixture), Box<dyn std::error::Error>> {
    let (cls, sem) = (Uuid::new_v4(), Uuid::new_v4());
    let t_present = DateTime::parse_from_rfc3339("2026-08-10T06:55:00Z")?.with_timezone(&Utc);
    let t_late = DateTime::parse_from_rfc3339("2026-08-10T07:20:00Z")?.with_timezone(&Utc);
    let mut world = AttendanceWorld::default();
    let enr_ids = seed_linked_suggestions(&mut world, cls, sem, t_present, t_late);
    let enr_no_user = Uuid::new_v4();
    world.enrollments.insert(
        enr_no_user,
        make_enrollment(
            enr_no_user,
            Uuid::new_v4(),
            cls,
            sem,
            None,
            "Tanpa Akun",
            "ACTIVE",
        ),
    );
    world.gate_rows.push(gate_row(
        Uuid::new_v4(),
        PresenceDayStatus::Present,
        t_present,
        t_late,
    ));
    let all_linked = enr_ids.iter().map(Uuid::to_string).collect();
    let expected_unscanned = enr_ids[2..].iter().map(Uuid::to_string).collect();
    Ok((
        world,
        SuggestionsFixture {
            cls,
            sem,
            enr_present: enr_ids[0],
            enr_late: enr_ids[1],
            expected_unscanned,
            all_linked,
        },
    ))
}

fn string_set(val: &Value) -> HashSet<String> {
    val.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

async fn assert_degraded_suggestions(
    ctx: &TestCtx,
    url: &str,
    mode: u8,
    expected_unscanned: &HashSet<String>,
) -> TestResult {
    ctx.presence_mode.store(mode, Ordering::SeqCst);
    let (status, body) = get(ctx, url, Some("reader")).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["available"], false);
    assert_eq!(body["data"]["date"], "2026-08-10");
    assert_eq!(body["data"]["suggestions"], json!([]));
    assert_eq!(
        string_set(&body["data"]["unscannedEnrollmentIds"]),
        *expected_unscanned
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn attendance_suggestions_maps_only_present_and_late_and_degrades_on_failure_and_timeout(
    pool: PgPool,
) -> TestResult {
    let (world, fx) = build_suggestions_world()?;
    let identity = MockIdentityPort::new()
        .with_user("reader", Uuid::new_v4(), &["attendances.read"])
        .with_user("no-perm", Uuid::new_v4(), &["student-scores.read"]);
    let ctx = setup_app(pool, world, identity, Some(Duration::from_millis(120))).await?;
    let url = format!(
        "/attendances/suggestions?classroomId={}&semesterId={}&date=2026-08-10",
        fx.cls, fx.sem
    );
    assert_eq!(get(&ctx, &url, None).await?.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        get(&ctx, &url, Some("no-perm")).await?.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        get(
            &ctx,
            &format!(
                "/attendances/suggestions?classroomId={}&semesterId={}&date=bad",
                fx.cls, fx.sem
            ),
            Some("reader"),
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );

    let (st_ok, ok_body) = get(&ctx, &url, Some("reader")).await?;
    assert_eq!(
        (st_ok, ok_body["data"]["available"].as_bool()),
        (StatusCode::OK, Some(true))
    );
    assert_eq!(ok_body["data"]["date"], "2026-08-10");
    let suggs = ok_body["data"]["suggestions"]
        .as_array()
        .ok_or("suggestions array")?;
    assert_eq!(suggs.len(), 2);
    let p_row = suggs
        .iter()
        .find(|s| s["enrollmentId"] == fx.enr_present.to_string())
        .ok_or("present suggestion")?;
    assert_eq!(
        (
            p_row["suggestedStatus"].as_str(),
            p_row["lateMinutes"].as_i64(),
            p_row["checkInAt"].as_str()
        ),
        (Some("PRESENT"), Some(0), Some("2026-08-10T06:55:00Z"))
    );
    let l_row = suggs
        .iter()
        .find(|s| s["enrollmentId"] == fx.enr_late.to_string())
        .ok_or("late suggestion")?;
    assert_eq!(
        (
            l_row["suggestedStatus"].as_str(),
            l_row["lateMinutes"].as_i64()
        ),
        (Some("LATE"), Some(15))
    );
    assert_eq!(
        string_set(&ok_body["data"]["unscannedEnrollmentIds"]),
        fx.expected_unscanned
    );

    let (db_rows,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM attendances")
        .fetch_one(&ctx.pool)
        .await?;
    assert_eq!(db_rows, 0);

    assert_degraded_suggestions(&ctx, &url, PRESENCE_FAIL_500, &fx.all_linked).await?;
    assert_degraded_suggestions(&ctx, &url, PRESENCE_TIMEOUT, &fx.all_linked).await
}
