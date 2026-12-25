mod common;
#[path = "assessment_http_tests/helpers.rs"]
mod helpers;

use assessment_service::openapi::build_openapi_document;
use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use helpers::{
    ExamScoreSeed, PlatformWorld, TestCtx, del, full_identity, get, insert_exam_score,
    make_assignment, make_enrollment, make_profile, patch, post, put, setup_app,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

const TEACHER_PERMS: &[&str] = &[
    "assessment-items.read",
    "assessment-items.create",
    "assessment-items.update",
    "assessment-items.delete",
    "student-scores.read",
    "student-scores.create",
    "student-scores.update",
    "student-scores.delete",
    "student-scores.manage-assigned",
    "exam-scores.read",
];

const MANAGER_PERMS: &[&str] = &[
    "assessment-items.read",
    "assessment-items.create",
    "assessment-items.update",
    "assessment-items.delete",
    "student-scores.read",
    "student-scores.create",
    "student-scores.update",
    "student-scores.delete",
    "student-scores.manage",
    "exam-scores.read",
];

struct FixtureIds {
    teacher_user: Uuid,
    other_user: Uuid,
    ta_1: Uuid,
    ta_2: Uuid,
    cls_1: Uuid,
    sem_1: Uuid,
}

fn seed_world() -> (FixtureIds, PlatformWorld) {
    let teacher_user = Uuid::new_v4();
    let teacher_emp = Uuid::new_v4();
    let other_user = Uuid::new_v4();
    let other_emp = Uuid::new_v4();
    let ta_1 = Uuid::new_v4();
    let ta_2 = Uuid::new_v4();
    let cls_1 = Uuid::new_v4();
    let cls_2 = Uuid::new_v4();
    let sub_1 = Uuid::new_v4();
    let sem_1 = Uuid::new_v4();

    let mut world = PlatformWorld::default();
    world.assignments.insert(
        ta_1,
        make_assignment(ta_1, teacher_emp, teacher_user, cls_1, sub_1, sem_1),
    );
    world.assignments.insert(
        ta_2,
        make_assignment(ta_2, other_emp, other_user, cls_2, sub_1, sem_1),
    );
    world.employee_by_user.insert(teacher_user, teacher_emp);
    world.employee_by_user.insert(other_user, other_emp);
    world
        .profiles
        .insert(teacher_user, make_profile(teacher_user, "Guru Satu"));
    world
        .profiles
        .insert(other_user, make_profile(other_user, "Guru Dua"));
    let ids = FixtureIds {
        teacher_user,
        other_user,
        ta_1,
        ta_2,
        cls_1,
        sem_1,
    };
    (ids, world)
}

const EXPECTED_OPENAPI_OPS: [(&str, &str); 18] = [
    ("/paths/~1assessment-items/get", "GET /assessment-items"),
    ("/paths/~1assessment-items/post", "POST /assessment-items"),
    (
        "/paths/~1assessment-items~1{id}/get",
        "GET /assessment-items/{id}",
    ),
    (
        "/paths/~1assessment-items~1{id}/patch",
        "PATCH /assessment-items/{id}",
    ),
    (
        "/paths/~1assessment-items~1{id}/delete",
        "DELETE /assessment-items/{id}",
    ),
    ("/paths/~1assessment-weights/get", "GET /assessment-weights"),
    ("/paths/~1assessment-weights/put", "PUT /assessment-weights"),
    ("/paths/~1student-scores/get", "GET /student-scores"),
    ("/paths/~1student-scores~1me/get", "GET /student-scores/me"),
    (
        "/paths/~1student-scores~1roster/get",
        "GET /student-scores/roster",
    ),
    (
        "/paths/~1student-scores~1{id}/get",
        "GET /student-scores/{id}",
    ),
    (
        "/paths/~1student-scores~1bulk/post",
        "POST /student-scores/bulk",
    ),
    (
        "/paths/~1student-scores~1assigned~1bulk/post",
        "POST /student-scores/assigned/bulk",
    ),
    (
        "/paths/~1exam-item-imports~1titles/get",
        "GET /exam-item-imports/titles",
    ),
    (
        "/paths/~1exam-item-imports~1preview/post",
        "POST /exam-item-imports/preview",
    ),
    (
        "/paths/~1exam-item-imports~1apply/post",
        "POST /exam-item-imports/apply",
    ),
    (
        "/paths/~1exam-scores~1adjustments/get",
        "GET /exam-scores/adjustments",
    ),
    (
        "/paths/~1exam-scores~1adjustments/put",
        "PUT /exam-scores/adjustments",
    ),
];

#[test]
fn openapi_registers_all_18_assessment_operations() -> TestResult {
    let doc = build_openapi_document();
    let json = serde_json::to_value(&doc)?;
    for (pointer, label) in EXPECTED_OPENAPI_OPS {
        assert!(
            json.pointer(pointer).is_some(),
            "missing OpenAPI operation {label}"
        );
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assessment_items_create_duplicate_and_ownership(pool: PgPool) -> TestResult {
    let (fx, mut world) = seed_world();
    let enr_1 = Uuid::new_v4();
    world.enrollments.insert(
        enr_1,
        make_enrollment(
            enr_1,
            Uuid::new_v4(),
            Uuid::new_v4(),
            fx.cls_1,
            fx.sem_1,
            "Ahmad",
            "ACTIVE",
        ),
    );
    let identity = full_identity(
        full_identity(
            full_identity(
                MockIdentityPort::new(),
                "t1",
                fx.teacher_user,
                TEACHER_PERMS,
            ),
            "t2",
            fx.other_user,
            TEACHER_PERMS,
        ),
        "mgr",
        Uuid::new_v4(),
        MANAGER_PERMS,
    );
    let ctx = setup_app(pool, world, identity).await?;
    assert_eq!(
        get(&ctx, "/assessment-items", "bad").await?.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        post(
            &ctx,
            "/assessment-items",
            "t2",
            json!({ "teachingAssignmentId": fx.ta_1, "name": "UH 1", "type": "DAILY" })
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );
    let (st, created) = post(
        &ctx,
        "/assessment-items",
        "t1",
        json!({ "teachingAssignmentId": fx.ta_1, "name": "  UH 1  ", "type": "DAILY", "weight": 2, "maxScore": 100, "material": "Aljabar", "kktp": 75, "assessmentDate": "2026-10-05" }),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(created["data"]["name"], "UH 1");
    assert_eq!(created["data"]["studentCount"], 1);
    assert_eq!(
        created["data"]["teachingAssignment"]["employee"]["user"]["profile"]["name"],
        "Guru Satu"
    );
    assert_eq!(
        post(
            &ctx,
            "/assessment-items",
            "t1",
            json!({ "teachingAssignmentId": fx.ta_1, "name": "uh 1", "type": "ASSIGNMENT" })
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        post(
            &ctx,
            "/assessment-items",
            "mgr",
            json!({ "teachingAssignmentId": fx.ta_2, "name": "UH 1", "type": "DAILY" })
        )
        .await?
        .0,
        StatusCode::CREATED
    );
    assert_eq!(
        post(
            &ctx,
            "/assessment-items",
            "mgr",
            json!({ "teachingAssignmentId": Uuid::new_v4(), "name": "Bad TA", "type": "DAILY" })
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        post(
            &ctx,
            "/assessment-items",
            "t1",
            json!({ "teachingAssignmentId": fx.ta_1, "name": "   ", "type": "DAILY" })
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        post(&ctx, "/assessment-items", "t1", json!({ "teachingAssignmentId": fx.ta_1, "name": "Bad KKTP", "type": "DAILY", "kktp": 105 })).await?.0,
        StatusCode::BAD_REQUEST
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assessment_items_list_excludes_final_override_and_soft_deleted(
    pool: PgPool,
) -> TestResult {
    let (fx, world) = seed_world();
    let identity = full_identity(
        full_identity(
            MockIdentityPort::new(),
            "t1",
            fx.teacher_user,
            TEACHER_PERMS,
        ),
        "t2",
        fx.other_user,
        TEACHER_PERMS,
    );
    let ctx = setup_app(pool, world, identity).await?;
    let (_, c1) = post(
        &ctx,
        "/assessment-items",
        "t1",
        json!({ "teachingAssignmentId": fx.ta_1, "name": "UH 1", "type": "DAILY" }),
    )
    .await?;
    let (_, c2) = post(
        &ctx,
        "/assessment-items",
        "t2",
        json!({ "teachingAssignmentId": fx.ta_2, "name": "Tugas", "type": "ASSIGNMENT" }),
    )
    .await?;
    let id1 = c1["data"]["id"].as_str().ok_or("missing id")?;
    assert!(!c2["data"]["id"].is_null());

    sqlx::query(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type, is_final_override) \
         VALUES ($1, 'Nilai Akhir Manual', 'FINAL', TRUE)",
    )
    .bind(fx.ta_1)
    .execute(&ctx.pool)
    .await?;

    let (st_csv, list_csv) = get(
        &ctx,
        &format!(
            "/assessment-items?teachingAssignmentIds={},{}&limit=10",
            fx.ta_1, fx.ta_2
        ),
        "t1",
    )
    .await?;
    assert_eq!(st_csv, StatusCode::OK);
    assert_eq!(list_csv["meta"]["total"], 2);
    let (st_rep, list_rep) = get(
        &ctx,
        &format!(
            "/assessment-items?teachingAssignmentIds={}&teachingAssignmentIds={}&type=DAILY",
            fx.ta_1, fx.ta_2
        ),
        "t1",
    )
    .await?;
    assert_eq!(st_rep, StatusCode::OK);
    assert_eq!(list_rep["meta"]["total"], 1);

    assert_eq!(
        patch(
            &ctx,
            &format!("/assessment-items/{id1}"),
            "t2",
            json!({ "name": "X" })
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );
    let (st_p, patched) = patch(
        &ctx,
        &format!("/assessment-items/{id1}"),
        "t1",
        json!({ "name": " uh 1 ", "material": null, "kktp": 80 }),
    )
    .await?;
    assert_eq!(st_p, StatusCode::OK);
    assert_eq!(patched["data"]["name"], "uh 1");
    assert_eq!(patched["data"]["kktp"], 80);

    let (status, _) = del(&ctx, &format!("/assessment-items/{id1}"), "t2").await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = del(&ctx, &format!("/assessment-items/{id1}"), "t1").await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        get(&ctx, &format!("/assessment-items/{id1}"), "t1")
            .await?
            .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(
            &ctx,
            &format!("/assessment-items?teachingAssignmentId={}", fx.ta_1),
            "t1"
        )
        .await?
        .1["meta"]["total"],
        0
    );
    let recorded = common::recorded_actions(&ctx.server).await?;
    assert_eq!(
        recorded,
        [
            "assessment-items.create",
            "assessment-items.create",
            "assessment-items.update",
            "assessment-items.delete"
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assessment_weights_get_and_atomic_put(pool: PgPool) -> TestResult {
    let (fx, world) = seed_world();
    let identity = full_identity(
        full_identity(
            MockIdentityPort::new(),
            "t1",
            fx.teacher_user,
            TEACHER_PERMS,
        ),
        "t2",
        fx.other_user,
        TEACHER_PERMS,
    );
    let ctx = setup_app(pool, world, identity).await?;

    let (st_get, body) = get(
        &ctx,
        &format!("/assessment-weights?teachingAssignmentId={}", fx.ta_1),
        "t1",
    )
    .await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(body["data"].as_array().map(Vec::len), Some(5));
    assert_eq!(
        get(
            &ctx,
            &format!(
                "/assessment-weights?teachingAssignmentId={}",
                Uuid::new_v4()
            ),
            "t1"
        )
        .await?
        .0,
        StatusCode::NOT_FOUND
    );

    assert_eq!(
        put(&ctx, "/assessment-weights", "t1", json!({ "teachingAssignmentId": fx.ta_1, "weights": [{ "type": "DAILY", "weight": 90 }] })).await?.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        put(&ctx, "/assessment-weights", "t2", json!({ "teachingAssignmentId": fx.ta_1, "weights": [{ "type": "DAILY", "weight": 100 }] })).await?.0,
        StatusCode::FORBIDDEN
    );
    let (st_put, saved) = put(
        &ctx,
        "/assessment-weights",
        "t1",
        json!({
            "teachingAssignmentId": fx.ta_1,
            "weights": [
                { "type": "DAILY", "weight": 33.33 },
                { "type": "MIDTERM", "weight": 33.33 },
                { "type": "FINAL", "weight": 33.34 },
                { "type": "PRACTICAL", "weight": 0 }
            ]
        }),
    )
    .await?;
    assert_eq!(st_put, StatusCode::OK);
    assert_eq!(saved["data"].as_array().map(Vec::len), Some(4));
    assert_zero_weight_marker_persisted(&ctx, fx.ta_1).await
}

async fn assert_zero_weight_marker_persisted(ctx: &TestCtx, ta_id: Uuid) -> TestResult {
    let (st_marker, marker_saved) = put(
        ctx,
        "/assessment-weights",
        "t1",
        json!({
            "teachingAssignmentId": ta_id,
            "weights": [
                { "type": "DAILY", "weight": 60 },
                { "type": "MIDTERM", "weight": 0 },
                { "type": "FINAL", "weight": 40 }
            ]
        }),
    )
    .await?;
    assert_eq!(st_marker, StatusCode::OK);
    assert_eq!(marker_saved["data"].as_array().map(Vec::len), Some(3));
    let db_zero_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM assessment_weights \
         WHERE teaching_assignment_id = $1 AND type = 'MIDTERM' AND weight = 0",
    )
    .bind(ta_id)
    .fetch_one(&ctx.pool)
    .await?;
    assert_eq!(db_zero_count, 1);
    let (_, after) = get(
        ctx,
        &format!("/assessment-weights?teachingAssignmentId={ta_id}"),
        "t1",
    )
    .await?;
    let practical = after["data"]
        .as_array()
        .and_then(|r| r.iter().find(|x| x["type"] == "PRACTICAL"))
        .ok_or("missing PRACTICAL")?;
    assert_eq!(practical["weight"], 0.0);
    Ok(())
}

async fn setup_scores_ctx(
    pool: PgPool,
) -> Result<(TestCtx, FixtureIds, Uuid, Uuid, Uuid, Uuid, String), Box<dyn std::error::Error>> {
    let (fx, mut world) = seed_world();
    let (enr_1, enr_2, stu_1, stu_2) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let (stu_1_user, stu_2_user) = (Uuid::new_v4(), Uuid::new_v4());
    world.enrollments.insert(
        enr_1,
        make_enrollment(
            enr_1, stu_1, stu_1_user, fx.cls_1, fx.sem_1, "Zaki", "ACTIVE",
        ),
    );
    world.enrollments.insert(
        enr_2,
        make_enrollment(
            enr_2, stu_2, stu_2_user, fx.cls_1, fx.sem_1, "Ali", "ACTIVE",
        ),
    );
    world.student_by_user.insert(stu_1_user, stu_1);
    world.student_by_user.insert(stu_2_user, stu_2);
    let (homeroom_user, homeroom_emp) = (Uuid::new_v4(), Uuid::new_v4());
    world.employee_by_user.insert(homeroom_user, homeroom_emp);
    world.supervisors.insert((homeroom_emp, fx.cls_1, fx.sem_1));
    let id = full_identity(
        MockIdentityPort::new(),
        "t1",
        fx.teacher_user,
        TEACHER_PERMS,
    );
    let id = full_identity(id, "mgr", Uuid::new_v4(), MANAGER_PERMS);
    let id = full_identity(
        id,
        "homeroom",
        homeroom_user,
        &["student-scores.manage-assigned"],
    );
    let id = full_identity(id, "stu1", stu_1_user, &["student-scores.read-own"]);
    let id = full_identity(id, "nonstu", Uuid::new_v4(), &["student-scores.read-own"]);
    let ctx = setup_app(pool, world, id).await?;
    let (_, item) = post(&ctx, "/assessment-items", "t1", json!({ "teachingAssignmentId": fx.ta_1, "name": "Tugas 1", "type": "ASSIGNMENT", "maxScore": 100 })).await?;
    let item_id = item["data"]["id"].as_str().ok_or("item id")?.to_owned();
    Ok((ctx, fx, enr_1, enr_2, stu_2, homeroom_user, item_id))
}

#[sqlx::test(migrations = "./migrations")]
async fn single_score_writes_are_gone_and_me_is_isolated(pool: PgPool) -> TestResult {
    let (ctx, fx, enr_1, _, stu_2, _, item_id) = setup_scores_ctx(pool).await?;
    let single = json!({ "enrollmentId": enr_1, "assessmentItemId": item_id, "score": 82 });
    assert_eq!(
        post(&ctx, "/student-scores", "t1", single).await?.0,
        StatusCode::METHOD_NOT_ALLOWED
    );
    let stored: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM student_scores")
        .fetch_one(&ctx.pool)
        .await?;
    assert_eq!(stored, 0);

    let bulk = json!({ "assessmentItemId": item_id, "records": [{ "enrollmentId": enr_1, "score": 82, "note": "Baik" }] });
    assert_eq!(
        post(&ctx, "/student-scores/assigned/bulk", "t1", bulk)
            .await?
            .0,
        StatusCode::CREATED
    );
    let score_id: Uuid = sqlx::query_scalar("SELECT id FROM student_scores")
        .fetch_one(&ctx.pool)
        .await?;
    let uri = format!("/student-scores/{score_id}");
    assert_eq!(
        patch(&ctx, &uri, "t1", json!({ "score": 12 })).await?.0,
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(
        del(&ctx, &uri, "t1").await?.0,
        StatusCode::METHOD_NOT_ALLOWED
    );
    let (st_kept, kept) = get(&ctx, &uri, "t1").await?;
    assert_eq!(
        (st_kept, kept["data"]["score"].as_f64()),
        (StatusCode::OK, Some(82.0))
    );

    let (_, other_item) = post(
        &ctx,
        "/assessment-items",
        "mgr",
        json!({ "teachingAssignmentId": fx.ta_2, "name": "UH Kelas Lain", "type": "DAILY" }),
    )
    .await?;
    let foreign = json!({ "assessmentItemId": other_item["data"]["id"], "records": [{ "enrollmentId": enr_1, "score": 90 }] });
    assert_eq!(
        post(&ctx, "/student-scores/assigned/bulk", "t1", foreign)
            .await?
            .0,
        StatusCode::FORBIDDEN
    );
    let (st_me, me) = get(
        &ctx,
        &format!("/student-scores/me?studentId={stu_2}"),
        "stu1",
    )
    .await?;
    assert_eq!(st_me, StatusCode::OK);
    assert_eq!(me["meta"]["total"], 1);
    assert_eq!(me["data"][0]["enrollmentId"], enr_1.to_string());
    let (st_non, non) = get(&ctx, "/student-scores/me", "nonstu").await?;
    assert_eq!(st_non, StatusCode::OK);
    assert_eq!(non["meta"]["total"], 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn student_scores_bulk_tristate_roster_and_assigned_homeroom(pool: PgPool) -> TestResult {
    let (ctx, fx, enr_1, enr_2, _, homeroom_user, item_id) = setup_scores_ctx(pool).await?;
    let enr_other = Uuid::new_v4();
    assert_eq!(post(&ctx, "/student-scores/bulk", "mgr", json!({ "assessmentItemId": item_id, "records": [{ "enrollmentId": enr_1, "score": 70, "adjustedScore": 91 }] })).await?.0, StatusCode::CREATED);
    assert_eq!(post(&ctx, "/student-scores/bulk", "mgr", json!({ "assessmentItemId": item_id, "records": [{ "enrollmentId": enr_1, "score": 72 }] })).await?.0, StatusCode::CREATED);
    let (_, roster_mid) = get(
        &ctx,
        &format!("/student-scores/roster?assessmentItemId={item_id}"),
        "t1",
    )
    .await?;
    let items_mid = roster_mid["data"]["items"].as_array().ok_or("items")?;
    assert_eq!(items_mid[0]["studentName"], "Ali");
    assert!(items_mid[0]["score"].is_null());
    assert_eq!(items_mid[1]["score"], 72.0);
    assert_eq!(items_mid[1]["adjustedScore"], 91.0);
    assert_eq!(
        get(&ctx, "/student-scores/me", "stu1").await?.1["data"][0]["score"],
        91.0
    );
    assert_eq!(post(&ctx, "/student-scores/bulk", "mgr", json!({ "assessmentItemId": item_id, "records": [{ "enrollmentId": enr_1, "adjustedScore": null }] })).await?.0, StatusCode::CREATED);
    let (_, roster_clr) = get(
        &ctx,
        &format!("/student-scores/roster?assessmentItemId={item_id}"),
        "t1",
    )
    .await?;
    assert!(roster_clr["data"]["items"][1]["adjustedScore"].is_null());
    assert_eq!(roster_clr["data"]["items"][1]["score"], 72.0);
    assert_eq!(post(&ctx, "/student-scores/assigned/bulk", "homeroom", json!({ "assessmentItemId": item_id, "records": [{ "enrollmentId": enr_2, "score": 88 }] })).await?.0, StatusCode::CREATED);
    assert_eq!(post(&ctx, "/student-scores/assigned/bulk", "homeroom", json!({ "assessmentItemId": item_id, "records": [{ "enrollmentId": enr_other, "score": 88 }] })).await?.0, StatusCode::FORBIDDEN);
    let (_, all) = get(
        &ctx,
        &format!(
            "/student-scores?classroomId={}&semesterId={}&assessmentItemId={item_id}",
            fx.cls_1, fx.sem_1
        ),
        "t1",
    )
    .await?;
    let row2 = all["data"]
        .as_array()
        .and_then(|r| r.iter().find(|x| x["enrollmentId"] == enr_2.to_string()))
        .ok_or("enr2")?;
    assert_eq!(row2["correctedById"], homeroom_user.to_string());
    assert!(!row2["correctedAt"].is_null());
    let recorded = common::recorded_actions(&ctx.server).await?;
    assert_eq!(
        recorded,
        [
            "assessment-items.create",
            "student-scores.save",
            "student-scores.save",
            "student-scores.save",
            "student-scores.save"
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn exam_item_imports_and_adjustments_flows(pool: PgPool) -> TestResult {
    let (fx, mut world) = seed_world();
    let ta = world
        .assignments
        .get(&fx.ta_1)
        .cloned()
        .ok_or("missing ta_1")?;
    let enr_1 = Uuid::new_v4();
    let stu_1 = Uuid::new_v4();
    world.enrollments.insert(
        enr_1,
        make_enrollment(
            enr_1,
            stu_1,
            Uuid::new_v4(),
            fx.cls_1,
            fx.sem_1,
            "Budi",
            "ACTIVE",
        ),
    );
    let identity = full_identity(
        full_identity(
            MockIdentityPort::new(),
            "t1",
            fx.teacher_user,
            TEACHER_PERMS,
        ),
        "rall",
        Uuid::new_v4(),
        &[
            "exam-scores.read",
            "exam-scores.read-all",
            "student-scores.update",
        ],
    );
    let ctx = setup_app(pool, world, identity).await?;
    insert_exam_score(
        &ctx.pool,
        &ta,
        ExamScoreSeed {
            enrollment_id: enr_1,
            student_id: stu_1,
            student_name: "Budi",
            exam_title: "ASAS Matematika",
            exam_type: Some("FINAL"),
            score: 64.0,
        },
    )
    .await?;
    insert_exam_score(
        &ctx.pool,
        &ta,
        ExamScoreSeed {
            enrollment_id: Uuid::new_v4(),
            student_id: Uuid::new_v4(),
            student_name: "Luar",
            exam_title: "ASAS Matematika",
            exam_type: Some("FINAL"),
            score: 77.0,
        },
    )
    .await?;

    let (st_t, titles) = get(
        &ctx,
        &format!("/exam-item-imports/titles?teachingAssignmentId={}", fx.ta_1),
        "t1",
    )
    .await?;
    assert_eq!(
        (st_t, &titles["data"]["titles"]),
        (StatusCode::OK, &json!(["ASAS Matematika"]))
    );
    let (st_p, prev) = post(
        &ctx,
        "/exam-item-imports/preview",
        "t1",
        json!({ "teachingAssignmentId": fx.ta_1, "examTitle": "ASAS Matematika" }),
    )
    .await?;
    assert_eq!(
        (st_p, prev["data"]["itemExists"].as_bool()),
        (StatusCode::OK, Some(false))
    );
    assert_eq!(
        (
            prev["data"]["matched"].as_array().map(Vec::len),
            prev["data"]["unmatched"].as_array().map(Vec::len)
        ),
        (Some(1), Some(1))
    );
    let (st_a, app) = post(
        &ctx,
        "/exam-item-imports/apply",
        "t1",
        json!({ "teachingAssignmentId": fx.ta_1, "examTitle": "ASAS Matematika" }),
    )
    .await?;
    assert_eq!(
        (
            st_a,
            app["data"]["applied"].as_i64(),
            app["data"]["unmatched"].as_i64()
        ),
        (StatusCode::OK, Some(1), Some(1))
    );

    post(
        &ctx,
        "/assessment-items",
        "t1",
        json!({ "teachingAssignmentId": fx.ta_1, "name": "ASTS Matematika", "type": "ASSIGNMENT" }),
    )
    .await?;
    insert_exam_score(
        &ctx.pool,
        &ta,
        ExamScoreSeed {
            enrollment_id: enr_1,
            student_id: stu_1,
            student_name: "Budi",
            exam_title: "ASTS Matematika",
            exam_type: Some("MIDTERM"),
            score: 80.0,
        },
    )
    .await?;
    assert_eq!(
        post(
            &ctx,
            "/exam-item-imports/preview",
            "t1",
            json!({ "teachingAssignmentId": fx.ta_1, "examTitle": "ASTS Matematika" })
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );

    let adj_uri = format!(
        "/exam-scores/adjustments?classroomId={}&subjectId={}&semesterId={}&examTitle=ASAS%20Matematika",
        ta.classroom_id, ta.subject_id, ta.semester_id
    );
    let (st_r, adj_r) = get(&ctx, &adj_uri, "rall").await?;
    assert_eq!(
        (
            st_r,
            adj_r["data"]["canEdit"].as_bool(),
            adj_r["data"]["rows"][0]["originalScore"].as_f64()
        ),
        (StatusCode::OK, Some(false), Some(64.0))
    );
    let body = json!({ "classroomId": ta.classroom_id, "subjectId": ta.subject_id, "semesterId": ta.semester_id, "examTitle": "ASAS Matematika", "scores": [{ "studentId": stu_1, "adjustedScore": 75 }] });
    assert_eq!(
        put(&ctx, "/exam-scores/adjustments", "rall", body.clone())
            .await?
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        put(&ctx, "/exam-scores/adjustments", "t1", body).await?.0,
        StatusCode::NO_CONTENT
    );
    let (_, adj_after) = get(&ctx, &adj_uri, "t1").await?;
    assert_eq!(
        (
            adj_after["data"]["canEdit"].as_bool(),
            adj_after["data"]["rows"][0]["originalScore"].as_f64(),
            adj_after["data"]["rows"][0]["adjustedScore"].as_f64()
        ),
        (Some(true), Some(64.0), Some(75.0))
    );
    let recorded = common::recorded_actions(&ctx.server).await?;
    assert_eq!(
        recorded,
        [
            "student-scores.import-exam",
            "assessment-items.create",
            "exam-scores.adjust"
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn exam_import_apply_preserves_adjusted_score_and_adjustments_clear_keeps_original(
    pool: PgPool,
) -> TestResult {
    let (fx, mut world) = seed_world();
    let ta = world
        .assignments
        .get(&fx.ta_1)
        .cloned()
        .ok_or("missing ta_1")?;
    let enr_1 = Uuid::new_v4();
    let stu_1 = Uuid::new_v4();
    world.enrollments.insert(
        enr_1,
        make_enrollment(
            enr_1,
            stu_1,
            Uuid::new_v4(),
            fx.cls_1,
            fx.sem_1,
            "Budi",
            "ACTIVE",
        ),
    );
    let id = full_identity(
        full_identity(
            MockIdentityPort::new(),
            "t1",
            fx.teacher_user,
            TEACHER_PERMS,
        ),
        "only_item",
        fx.teacher_user,
        &["assessment-items.create"],
    );
    let ctx = setup_app(pool, world, id).await?;
    insert_exam_score(
        &ctx.pool,
        &ta,
        ExamScoreSeed {
            enrollment_id: enr_1,
            student_id: stu_1,
            student_name: "Budi",
            exam_title: "ASTS Ganjil",
            exam_type: Some("MIDTERM"),
            score: 58.0,
        },
    )
    .await?;
    assert_eq!(
        post(
            &ctx,
            "/exam-item-imports/apply",
            "only_item",
            json!({ "teachingAssignmentId": fx.ta_1, "examTitle": "ASTS Ganjil" })
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    let adj_uri = format!(
        "/exam-scores/adjustments?classroomId={}&subjectId={}&semesterId={}&examTitle=ASTS%20Ganjil&examType=MIDTERM",
        ta.classroom_id, ta.subject_id, ta.semester_id
    );
    assert_eq!(put(&ctx, "/exam-scores/adjustments", "t1", json!({ "classroomId": ta.classroom_id, "subjectId": ta.subject_id, "semesterId": ta.semester_id, "examTitle": "ASTS Ganjil", "examType": "MIDTERM", "scores": [{ "studentId": stu_1, "adjustedScore": 72 }] })).await?.0, StatusCode::NO_CONTENT);
    assert_eq!(put(&ctx, "/exam-scores/adjustments", "t1", json!({ "classroomId": ta.classroom_id, "subjectId": ta.subject_id, "semesterId": ta.semester_id, "examTitle": "ASTS Ganjil", "examType": "MIDTERM", "scores": [{ "studentId": Uuid::new_v4(), "adjustedScore": 72 }] })).await?.0, StatusCode::BAD_REQUEST);

    let (st_app, applied) = post(
        &ctx,
        "/exam-item-imports/apply",
        "t1",
        json!({ "teachingAssignmentId": fx.ta_1, "examTitle": "ASTS Ganjil" }),
    )
    .await?;
    assert_eq!(
        (st_app, applied["data"]["applied"].as_i64()),
        (StatusCode::OK, Some(1))
    );
    let (_, second) = post(
        &ctx,
        "/exam-item-imports/apply",
        "t1",
        json!({ "teachingAssignmentId": fx.ta_1, "examTitle": "ASTS Ganjil" }),
    )
    .await?;
    assert_eq!(
        second["data"]["assessmentItemId"],
        applied["data"]["assessmentItemId"]
    );

    let (_, adj_mid) = get(&ctx, &adj_uri, "t1").await?;
    assert_eq!(
        (
            adj_mid["data"]["rows"][0]["originalScore"].as_f64(),
            adj_mid["data"]["rows"][0]["adjustedScore"].as_f64()
        ),
        (Some(58.0), Some(72.0))
    );
    assert_eq!(put(&ctx, "/exam-scores/adjustments", "t1", json!({ "classroomId": ta.classroom_id, "subjectId": ta.subject_id, "semesterId": ta.semester_id, "examTitle": "ASTS Ganjil", "examType": "MIDTERM", "scores": [{ "studentId": stu_1, "adjustedScore": null }] })).await?.0, StatusCode::NO_CONTENT);
    let (_, after_clr) = get(&ctx, &adj_uri, "t1").await?;
    assert_eq!(
        after_clr["data"]["rows"][0]["originalScore"].as_f64(),
        Some(58.0)
    );
    assert!(after_clr["data"]["rows"][0]["adjustedScore"].is_null());
    Ok(())
}

async fn setup_other_semester_scores_ctx(
    pool: PgPool,
) -> Result<(TestCtx, Uuid, Uuid, String), Box<dyn std::error::Error>> {
    let (fx, mut world) = seed_world();
    let sem_other = Uuid::new_v4();
    let (enr_same, enr_other) = (Uuid::new_v4(), Uuid::new_v4());
    for (eid, sem, name) in [
        (enr_same, fx.sem_1, "Ahmad"),
        (enr_other, sem_other, "Budi"),
    ] {
        let enr = make_enrollment(
            eid,
            Uuid::new_v4(),
            Uuid::new_v4(),
            fx.cls_1,
            sem,
            name,
            "ACTIVE",
        );
        world.enrollments.insert(eid, enr);
    }
    let (homeroom_user, homeroom_emp) = (Uuid::new_v4(), Uuid::new_v4());
    world.employee_by_user.insert(homeroom_user, homeroom_emp);
    world.supervisors.insert((homeroom_emp, fx.cls_1, fx.sem_1));
    world
        .supervisors
        .insert((homeroom_emp, fx.cls_1, sem_other));
    let id = full_identity(
        MockIdentityPort::new(),
        "t1",
        fx.teacher_user,
        TEACHER_PERMS,
    );
    let id = full_identity(id, "mgr", Uuid::new_v4(), MANAGER_PERMS);
    let id = full_identity(
        id,
        "homeroom",
        homeroom_user,
        &["student-scores.manage-assigned"],
    );
    let ctx = setup_app(pool, world, id).await?;
    let (_, item) = post(
        &ctx,
        "/assessment-items",
        "t1",
        json!({ "teachingAssignmentId": fx.ta_1, "name": "UH Sem 1", "type": "DAILY", "maxScore": 100 }),
    )
    .await?;
    let item_id = item["data"]["id"].as_str().ok_or("item id")?.to_owned();
    Ok((ctx, enr_same, enr_other, item_id))
}

#[sqlx::test(migrations = "./migrations")]
async fn student_scores_bulk_reject_same_classroom_different_semester_enrollment(
    pool: PgPool,
) -> TestResult {
    let (ctx, enr_same, enr_other, item_id) = setup_other_semester_scores_ctx(pool).await?;
    let bulk_bad = json!({ "assessmentItemId": item_id, "records": [{ "enrollmentId": enr_other, "score": 80 }] });
    for (uri, token) in [
        ("/student-scores/bulk", "mgr"),
        ("/student-scores/assigned/bulk", "t1"),
        ("/student-scores/assigned/bulk", "homeroom"),
    ] {
        assert_eq!(
            post(&ctx, uri, token, bulk_bad.clone()).await?.0,
            StatusCode::BAD_REQUEST
        );
    }

    let bulk_ok = json!({ "assessmentItemId": item_id, "records": [{ "enrollmentId": enr_same, "score": 90 }] });
    assert_eq!(
        post(&ctx, "/student-scores/bulk", "mgr", bulk_ok).await?.0,
        StatusCode::CREATED
    );

    let (other_count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM student_scores WHERE enrollment_id = $1")
            .bind(enr_other)
            .fetch_one(&ctx.pool)
            .await?;
    assert_eq!(other_count, 0);
    Ok(())
}
