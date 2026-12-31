mod common;
#[path = "homeroom_http_tests/helpers.rs"]
mod helpers;

use assessment_service::clients::academic_lookup::{
    AcademicSettingSummary, StudentAchievement, SubjectPlacementRef, TeachingAssignmentDetail,
};
use assessment_service::openapi::build_openapi_document;
use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use helpers::{
    HomeroomWorld, TestCtx, get, make_classroom, make_enrollment, make_profile, post_empty, put,
    register_semester, setup_app,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const HR_READ: &[&str] = &["homeroom-records.read"];
const HR_SUPERVISOR: &[&str] = &[
    "homeroom-records.read",
    "homeroom-records.manage",
    "student-scores.read",
];
const HR_ADMIN: &[&str] = &[
    "homeroom-records.read",
    "homeroom-records.read-all",
    "homeroom-records.manage",
    "homeroom-records.manage-all",
    "student-scores.read",
    "student-scores.update",
    "student-scores.manage",
];
const TEACHER_PERMS: &[&str] = &["student-scores.read", "student-scores.update"];

struct Fixture {
    ctx: TestCtx,
    sem_odd: Uuid,
    sem_even: Uuid,
    grade_id: Uuid,
    room_a: Uuid,
    room_empty: Uuid,
    sub_mtk: Uuid,
    sub_qh: Uuid,
    sub_custom: Uuid,
    ta_mtk: Uuid,
    ta_qh: Uuid,
    ta_custom: Uuid,
    enr_ali: Uuid,
    enr_budi: Uuid,
    enr_other: Uuid,
    u_teacher: Uuid,
}

struct FixtureIds {
    ay_id: Uuid,
    sem_odd: Uuid,
    sem_even: Uuid,
    grade_id: Uuid,
    room_a: Uuid,
    room_b: Uuid,
    room_empty: Uuid,
    sub_mtk: Uuid,
    sub_qh: Uuid,
    sub_custom: Uuid,
    ta_mtk: Uuid,
    ta_qh: Uuid,
    ta_custom: Uuid,
    emp_hr: Uuid,
    emp_teacher: Uuid,
    emp_other: Uuid,
    u_hr: Uuid,
    u_teacher: Uuid,
    u_other: Uuid,
    enr_ali: Uuid,
    enr_budi: Uuid,
    enr_cici: Uuid,
    enr_other: Uuid,
}

impl FixtureIds {
    fn new() -> Self {
        Self {
            ay_id: Uuid::new_v4(),
            sem_odd: Uuid::new_v4(),
            sem_even: Uuid::new_v4(),
            grade_id: Uuid::new_v4(),
            room_a: Uuid::new_v4(),
            room_b: Uuid::new_v4(),
            room_empty: Uuid::new_v4(),
            sub_mtk: Uuid::new_v4(),
            sub_qh: Uuid::new_v4(),
            sub_custom: Uuid::new_v4(),
            ta_mtk: Uuid::new_v4(),
            ta_qh: Uuid::new_v4(),
            ta_custom: Uuid::new_v4(),
            emp_hr: Uuid::new_v4(),
            emp_teacher: Uuid::new_v4(),
            emp_other: Uuid::new_v4(),
            u_hr: Uuid::new_v4(),
            u_teacher: Uuid::new_v4(),
            u_other: Uuid::new_v4(),
            enr_ali: Uuid::new_v4(),
            enr_budi: Uuid::new_v4(),
            enr_cici: Uuid::new_v4(),
            enr_other: Uuid::new_v4(),
        }
    }
}

fn populate_assignments(world: &mut HomeroomWorld, ids: &FixtureIds) {
    let entries = [
        (
            ids.ta_mtk,
            ids.emp_teacher,
            ids.u_teacher,
            ids.sub_mtk,
            Some("MTK"),
            "Matematika",
            Some(75),
        ),
        (
            ids.ta_qh,
            ids.emp_other,
            ids.u_other,
            ids.sub_qh,
            Some("QH"),
            "Al-Qur'an Hadits",
            Some(70),
        ),
        (
            ids.ta_custom,
            ids.emp_other,
            ids.u_other,
            ids.sub_custom,
            Some("NHW"),
            "Nahwu Shorof",
            None,
        ),
    ];
    for (ta_id, emp_id, emp_uid, sub_id, code, name, kkm) in entries {
        world.teaching_assignments.insert(
            ta_id,
            TeachingAssignmentDetail {
                id: ta_id,
                employee_id: emp_id,
                classroom_id: ids.room_a,
                subject_id: sub_id,
                semester_id: ids.sem_odd,
                subject_code: code.map(str::to_owned),
                subject_name: name.to_owned(),
                classroom_code: "VII-A".to_owned(),
                classroom_name: Some("Kelas VII-A".to_owned()),
                classroom_grade_id: ids.grade_id,
                classroom_academic_year_id: ids.ay_id,
                passing_score: kkm,
                employee_user_id: Some(emp_uid),
            },
        );
    }
}

fn populate_enrollments_and_profiles(world: &mut HomeroomWorld, ids: &FixtureIds) {
    let (u_ali, u_budi, u_cici, u_other_stu) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    world.enrollments.insert(
        ids.enr_ali,
        make_enrollment(ids.enr_ali, ids.room_a, ids.sem_odd, u_ali, "Ali", "001"),
    );
    world.enrollments.insert(
        ids.enr_budi,
        make_enrollment(ids.enr_budi, ids.room_a, ids.sem_odd, u_budi, "Budi", "002"),
    );
    world.enrollments.insert(
        ids.enr_cici,
        make_enrollment(ids.enr_cici, ids.room_a, ids.sem_odd, u_cici, "Cici", "003"),
    );
    world.enrollments.insert(
        ids.enr_other,
        make_enrollment(
            ids.enr_other,
            ids.room_b,
            ids.sem_odd,
            u_other_stu,
            "Dina",
            "004",
        ),
    );
    world
        .profiles
        .insert(u_ali, make_profile(u_ali, "Ali", "MALE", "Bandung"));
    world
        .profiles
        .insert(u_budi, make_profile(u_budi, "Budi", "MALE", "Garut"));
    world.profiles.insert(
        ids.u_teacher,
        make_profile(ids.u_teacher, "Ustadz Ahmad", "MALE", "Bandung"),
    );
    world.profiles.insert(
        ids.u_other,
        make_profile(ids.u_other, "Ustadzah Fatimah", "FEMALE", "Bandung"),
    );
}

fn populate_layouts_and_achievements(world: &mut HomeroomWorld, ids: &FixtureIds) {
    for (sort_order, (subject_id, label)) in (1..).zip([
        (ids.sub_qh, Some("Pendidikan Agama Islam")),
        (ids.sub_mtk, None),
        (ids.sub_custom, Some("Mapel Kepesantrenan")),
    ]) {
        world.subject_places.insert(
            subject_id,
            SubjectPlacementRef {
                subject_id,
                parent_label: label.map(str::to_owned),
                sort_order,
            },
        );
    }
    world.achievements.insert(
        ids.sem_odd,
        vec![StudentAchievement {
            enrollment_id: ids.enr_ali,
            name: "MTQ Provinsi".to_owned(),
            field_name: Some("Keagamaan".to_owned()),
            level_name: Some("Provinsi".to_owned()),
            rank: Some("Juara 1".to_owned()),
        }],
    );
}

fn populate_world(ids: &FixtureIds) -> HomeroomWorld {
    let mut world = HomeroomWorld {
        setting: Some(AcademicSettingSummary {
            default_passing_score: Some(72),
            weekly_holidays: vec![5],
        }),
        ..HomeroomWorld::default()
    };
    register_semester(&mut world, ids.sem_odd, ids.ay_id, "Ganjil", true);
    register_semester(&mut world, ids.sem_even, ids.ay_id, "Genap", false);
    let (summary_a, supervised_a) =
        make_classroom(ids.room_a, "VII-A", "Kelas VII-A", ids.grade_id);
    let (summary_b, supervised_b) =
        make_classroom(ids.room_b, "VII-B", "Kelas VII-B", ids.grade_id);
    let (summary_e, supervised_e) =
        make_classroom(ids.room_empty, "VII-C", "Kelas VII-C", ids.grade_id);
    world.classrooms.insert(ids.room_a, summary_a);
    world.classrooms.insert(ids.room_b, summary_b);
    world.classrooms.insert(ids.room_empty, summary_e);
    world.academic_year_classrooms.insert(
        ids.ay_id,
        vec![supervised_a.clone(), supervised_b, supervised_e],
    );
    world
        .supervised_by_employee
        .insert((ids.emp_hr, ids.sem_odd), vec![supervised_a.clone()]);
    world
        .supervised_by_employee
        .insert((ids.emp_hr, ids.sem_even), vec![supervised_a]);
    world.employee_by_user.insert(ids.u_hr, ids.emp_hr);
    world
        .employee_by_user
        .insert(ids.u_teacher, ids.emp_teacher);
    world.employee_by_user.insert(ids.u_other, ids.emp_other);
    populate_layouts_and_achievements(&mut world, ids);
    populate_assignments(&mut world, ids);
    populate_enrollments_and_profiles(&mut world, ids);
    world
}

async fn setup_fixture(pool: PgPool) -> Result<Fixture, Box<dyn std::error::Error>> {
    let ids = FixtureIds::new();
    let world = populate_world(&ids);
    let identity = MockIdentityPort::new()
        .with_user("homeroom", ids.u_hr, HR_SUPERVISOR)
        .with_user("teacher", ids.u_teacher, TEACHER_PERMS)
        .with_user("operator-teacher", ids.u_teacher, HR_ADMIN)
        .with_user("other", ids.u_other, HR_SUPERVISOR)
        .with_user("admin", Uuid::new_v4(), HR_ADMIN)
        .with_user("non-emp", Uuid::new_v4(), HR_READ)
        .with_user("no-perms", Uuid::new_v4(), &[]);
    let ctx = setup_app(pool, world, identity).await?;
    Ok(Fixture {
        ctx,
        sem_odd: ids.sem_odd,
        sem_even: ids.sem_even,
        grade_id: ids.grade_id,
        room_a: ids.room_a,
        room_empty: ids.room_empty,
        sub_mtk: ids.sub_mtk,
        sub_qh: ids.sub_qh,
        sub_custom: ids.sub_custom,
        ta_mtk: ids.ta_mtk,
        ta_qh: ids.ta_qh,
        ta_custom: ids.ta_custom,
        enr_ali: ids.enr_ali,
        enr_budi: ids.enr_budi,
        enr_other: ids.enr_other,
        u_teacher: ids.u_teacher,
    })
}

async fn seed_item(
    pool: &PgPool,
    ta_id: Uuid,
    name: &str,
    kind: &str,
    weight: f64,
    max_score: f64,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type, weight, max_score) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(ta_id)
    .bind(name)
    .bind(kind)
    .bind(weight)
    .bind(max_score)
    .fetch_one(pool)
    .await
}

async fn seed_score(
    pool: &PgPool,
    enr_id: Uuid,
    item_id: Uuid,
    score: f64,
    adjusted: Option<f64>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO student_scores (enrollment_id, assessment_item_id, score, adjusted_score) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(enr_id)
    .bind(item_id)
    .bind(score)
    .bind(adjusted)
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_weight(
    pool: &PgPool,
    ta_id: Uuid,
    kind: &str,
    weight: f64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO assessment_weights (teaching_assignment_id, type, weight) \
         VALUES ($1, $2, $3)",
    )
    .bind(ta_id)
    .bind(kind)
    .bind(weight)
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_submission(
    pool: &PgPool,
    ta_id: Uuid,
    submitted_by_id: Uuid,
    submitted_at: &str,
    weights: Value,
    rows: Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO score_submissions \
         (teaching_assignment_id, submitted_by_id, submitted_at, weights, rows) \
         VALUES ($1, $2, $3::timestamptz, $4, $5)",
    )
    .bind(ta_id)
    .bind(submitted_by_id)
    .bind(submitted_at)
    .bind(weights)
    .bind(rows)
    .execute(pool)
    .await?;
    Ok(())
}

#[test]
fn openapi_registers_all_9_homeroom_and_final_scores_operations() -> TestResult {
    let doc = build_openapi_document();
    let val = serde_json::to_value(&doc)?;
    let paths = val
        .get("paths")
        .and_then(Value::as_object)
        .ok_or("missing openapi paths")?;
    let expected = [
        ("/homeroom/classrooms", &["get"][..]),
        (
            "/homeroom/classrooms/{classroomId}/data",
            &["get", "put"][..],
        ),
        ("/homeroom/classrooms/{classroomId}/ledger", &["get"][..]),
        ("/final-scores/classrooms", &["get"][..]),
        ("/final-scores/classrooms/{classroomId}", &["get"][..]),
        (
            "/final-scores/classrooms/{classroomId}/subjects/{subjectId}",
            &["get"][..],
        ),
        (
            "/final-scores/classrooms/{classroomId}/subjects/{subjectId}/manual",
            &["put"][..],
        ),
        (
            "/final-scores/classrooms/{classroomId}/subjects/{subjectId}/submissions",
            &["post"][..],
        ),
    ];
    for (route, verbs) in expected {
        let item = paths
            .get(route)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("missing path {route}"))?;
        for verb in verbs {
            assert!(item.contains_key(*verb), "missing {verb} on {route}");
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn homeroom_classrooms_scopes_by_supervisor_and_read_all(pool: PgPool) -> TestResult {
    let fx = setup_fixture(pool).await?;
    let (st_401, _) = get(&fx.ctx.app, "/homeroom/classrooms", None).await?;
    assert_eq!(st_401, StatusCode::UNAUTHORIZED);
    let (st_403, _) = get(&fx.ctx.app, "/homeroom/classrooms", Some("no-perms")).await?;
    assert_eq!(st_403, StatusCode::FORBIDDEN);

    let (st_hr, hr_body) = get(&fx.ctx.app, "/homeroom/classrooms", Some("homeroom")).await?;
    assert_eq!(st_hr, StatusCode::OK);
    let hr_rooms = hr_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(hr_rooms.len(), 1);
    assert_eq!(hr_rooms[0]["id"], fx.room_a.to_string());

    let (st_adm, adm_body) = get(&fx.ctx.app, "/homeroom/classrooms", Some("admin")).await?;
    assert_eq!(st_adm, StatusCode::OK);
    assert_eq!(adm_body["data"].as_array().map(Vec::len), Some(3));

    let (st_ne, ne_body) = get(&fx.ctx.app, "/homeroom/classrooms", Some("non-emp")).await?;
    assert_eq!(st_ne, StatusCode::OK);
    assert_eq!(ne_body["data"].as_array().map(Vec::len), Some(0));

    let (st_404, _) = get(
        &fx.ctx.app,
        &format!("/homeroom/classrooms?semesterId={}", Uuid::new_v4()),
        Some("admin"),
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    Ok(())
}

async fn seed_cocurricular_rows(pool: &PgPool, fx: &Fixture) -> Result<(), sqlx::Error> {
    let act1: Uuid = sqlx::query_scalar(
        "INSERT INTO cocurricular_activities \
         (classroom_id, semester_id, dimension, description, created_by_id, created_at, \
          submitted_at, submitted_by_id, submitted_scores) \
         VALUES ($1, $2, 'Cinta Ilmu', 'Literasi pagi', $3, '2026-08-01T01:00:00Z', \
                 now(), $3, jsonb_build_object($4::text, 'SB')) RETURNING id",
    )
    .bind(fx.room_a)
    .bind(fx.sem_odd)
    .bind(fx.u_teacher)
    .bind(fx.enr_ali)
    .fetch_one(pool)
    .await?;
    let act2: Uuid = sqlx::query_scalar(
        "INSERT INTO cocurricular_activities \
         (classroom_id, semester_id, dimension, description, created_by_id, created_at, \
          submitted_at, submitted_by_id, submitted_scores) \
         VALUES ($1, $2, 'Kolaborasi', 'Kerja bakti', $3, '2026-08-02T01:00:00Z', \
                 now(), $3, jsonb_build_object($4::text, 'K')) RETURNING id",
    )
    .bind(fx.room_a)
    .bind(fx.sem_odd)
    .bind(fx.u_teacher)
    .bind(fx.enr_ali)
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO cocurricular_activities \
         (classroom_id, semester_id, dimension, description, created_by_id, deleted_at) \
         VALUES ($1, $2, 'Kemandirian', 'Dihapus', $3, now())",
    )
    .bind(fx.room_a)
    .bind(fx.sem_odd)
    .bind(fx.u_teacher)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO cocurricular_scores (activity_id, enrollment_id, level) \
         VALUES ($1, $3, 'SB'), ($2, $3, 'K')",
    )
    .bind(act1)
    .bind(act2)
    .bind(fx.enr_ali)
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_homeroom_data_rows(pool: &PgPool, fx: &Fixture) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO homeroom_records (enrollment_id, sick_days, worship_conduct, homeroom_note) \
         VALUES ($1, 5, 'A', 'Rajin belajar')",
    )
    .bind(fx.enr_ali)
    .execute(pool)
    .await?;
    for (enr, date, status, deleted) in [
        (fx.enr_ali, "2026-08-01", "SICK", false),
        (fx.enr_ali, "2026-08-02", "EXCUSED", false),
        (fx.enr_ali, "2026-08-03", "ABSENT", false),
        (fx.enr_ali, "2026-08-04", "ABSENT", true),
        (fx.enr_budi, "2026-08-01", "SICK", false),
        (fx.enr_budi, "2026-08-02", "SICK", false),
    ] {
        sqlx::query(
            "INSERT INTO attendances (enrollment_id, date, status, deleted_at) \
             VALUES ($1, $2::date, $3, CASE WHEN $4 THEN now() ELSE NULL END)",
        )
        .bind(enr)
        .bind(date)
        .bind(status)
        .bind(deleted)
        .execute(pool)
        .await?;
    }
    seed_cocurricular_rows(pool, fx).await
}

#[sqlx::test(migrations = "./migrations")]
async fn homeroom_data_prefills_absences_and_includes_achievements_and_cocurriculars(
    pool: PgPool,
) -> TestResult {
    let fx = setup_fixture(pool.clone()).await?;
    seed_homeroom_data_rows(&pool, &fx).await?;
    let url = format!("/homeroom/classrooms/{}/data", fx.room_a);

    let (st_403, _) = get(&fx.ctx.app, &url, Some("other")).await?;
    assert_eq!(st_403, StatusCode::FORBIDDEN);

    let (st, body) = get(&fx.ctx.app, &url, Some("homeroom")).await?;
    assert_eq!(st, StatusCode::OK);
    let data = &body["data"];
    assert_eq!(data["isEvenSemester"], false);
    assert_eq!(data["cocurricularActivityCount"], 2);
    let students = data["students"].as_array().ok_or("expected students")?;
    assert_eq!(students.len(), 3);
    assert_eq!(students[0]["studentName"], "Ali");
    assert_eq!(students[0]["gender"], "MALE");
    assert_eq!(students[0]["birthPlace"], "Bandung");
    assert_eq!(students[0]["sickDays"], 5);
    assert_eq!(students[0]["excusedDays"], 1);
    assert_eq!(students[0]["absentDays"], 1);
    assert_eq!(
        students[0]["achievements"],
        json!([{
            "name": "MTQ Provinsi",
            "note": "Juara 1 · Provinsi · Keagamaan",
            "level": "Provinsi",
            "rank": "Juara 1",
            "field": "Keagamaan"
        }])
    );
    assert_eq!(
        students[0]["cocurriculars"],
        json!([
            { "dimension": "Cinta Ilmu", "level": "SB", "predicate": "sangat baik", "description": "Literasi pagi" },
            { "dimension": "Kolaborasi", "level": "K", "predicate": "perlu bimbingan", "description": "Kerja bakti" }
        ])
    );
    assert_eq!(students[1]["studentName"], "Budi");
    assert_eq!(students[1]["sickDays"], 2);
    assert_eq!(students[1]["excusedDays"], 0);
    assert_eq!(students[1]["absentDays"], 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn homeroom_data_put_validates_and_persists_atomically(pool: PgPool) -> TestResult {
    let fx = setup_fixture(pool.clone()).await?;
    let odd_url = format!("/homeroom/classrooms/{}/data", fx.room_a);
    let even_url = format!(
        "/homeroom/classrooms/{}/data?semesterId={}",
        fx.room_a, fx.sem_even
    );

    let (st_403, _) = put(
        &fx.ctx.app,
        &odd_url,
        Some("other"),
        json!({ "students": [] }),
    )
    .await?;
    assert_eq!(st_403, StatusCode::FORBIDDEN);

    let (st_dup, _) = put(
        &fx.ctx.app,
        &odd_url,
        Some("homeroom"),
        json!({ "students": [{ "enrollmentId": fx.enr_ali }, { "enrollmentId": fx.enr_ali }] }),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::BAD_REQUEST);

    let (st_odd_promo, _) = put(
        &fx.ctx.app,
        &odd_url,
        Some("homeroom"),
        json!({ "students": [{ "enrollmentId": fx.enr_ali, "promotionStatus": "PROMOTED" }] }),
    )
    .await?;
    assert_eq!(st_odd_promo, StatusCode::BAD_REQUEST);

    let (st_foreign, _) = put(
        &fx.ctx.app,
        &odd_url,
        Some("homeroom"),
        json!({ "students": [{ "enrollmentId": fx.enr_other }] }),
    )
    .await?;
    assert_eq!(st_foreign, StatusCode::BAD_REQUEST);

    assert_even_semester_save(&pool, &fx, &even_url).await?;
    Ok(())
}

async fn seed_even_enrollments(pool: &PgPool, fx: &Fixture) -> Result<(Uuid, Uuid), sqlx::Error> {
    let enr_even_1 = Uuid::new_v4();
    let enr_even_2 = Uuid::new_v4();
    {
        let mut world = fx.ctx.world.write().await;
        world.enrollments.insert(
            enr_even_1,
            make_enrollment(
                enr_even_1,
                fx.room_a,
                fx.sem_even,
                Uuid::new_v4(),
                "Ali",
                "001",
            ),
        );
        world.enrollments.insert(
            enr_even_2,
            make_enrollment(
                enr_even_2,
                fx.room_a,
                fx.sem_even,
                Uuid::new_v4(),
                "Budi",
                "002",
            ),
        );
    }
    sqlx::query(
        "INSERT INTO attendances (enrollment_id, date, status) VALUES ($1, '2027-02-01', 'SICK')",
    )
    .bind(enr_even_1)
    .execute(pool)
    .await?;
    Ok((enr_even_1, enr_even_2))
}

async fn assert_even_semester_save(pool: &PgPool, fx: &Fixture, even_url: &str) -> TestResult {
    let (enr_even_1, enr_even_2) = seed_even_enrollments(pool, fx).await?;
    let payload = json!({
        "students": [
            {
                "enrollmentId": enr_even_1,
                "extracurriculars": [{ "name": "Pramuka", "score": 90, "grade": "A", "description": "Aktif" }],
                "worshipConduct": "A",
                "sickDays": 0,
                "excusedDays": 0,
                "absentDays": 0,
                "homeroomNote": "Pertahankan",
                "cocurricularNote": "Baik",
                "promotionStatus": "PROMOTED",
                "promotionTarget": "VIII"
            },
            { "enrollmentId": enr_even_2, "absentDays": 2 }
        ]
    });
    let (st_ok, body) = put(&fx.ctx.app, even_url, Some("homeroom"), payload).await?;
    assert_eq!(st_ok, StatusCode::OK);
    assert_eq!(body["data"]["saved"], 2);

    let (st_get, get_body) = get(&fx.ctx.app, even_url, Some("homeroom")).await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(get_body["data"]["isEvenSemester"], true);
    let ali = &get_body["data"]["students"][0];
    assert_eq!(ali["sickDays"], 0);
    assert_eq!(ali["promotionStatus"], "PROMOTED");
    assert_eq!(ali["promotionTarget"], "VIII");
    assert_eq!(ali["extracurriculars"][0]["name"], "Pramuka");
    Ok(())
}

fn sub_row(enr_id: Uuid, item_id: Uuid, name: &str, score: f64) -> Value {
    json!({
        "enrollmentId": enr_id,
        "assessmentItemId": item_id,
        "score": score,
        "originalScore": score,
        "adjusted": false,
        "note": null,
        "item": {
            "name": name,
            "type": "FINAL",
            "weight": 1.0,
            "maxScore": 100.0,
            "isFinalOverride": false,
            "material": null
        }
    })
}

async fn seed_ledger_rows(pool: &PgPool, fx: &Fixture) -> Result<(), sqlx::Error> {
    let item_mtk = seed_item(pool, fx.ta_mtk, "ASAS", "FINAL", 1.0, 100.0).await?;
    let item_qh = seed_item(pool, fx.ta_qh, "ASAS", "FINAL", 1.0, 100.0).await?;
    let item_custom = seed_item(pool, fx.ta_custom, "ASAS", "FINAL", 1.0, 100.0).await?;
    seed_score(pool, fx.enr_ali, item_custom, 99.0, None).await?;
    seed_score(pool, fx.enr_ali, item_mtk, 40.0, None).await?;
    let w = json!([{ "type": "FINAL", "weight": 100.0 }]);
    seed_submission(
        pool,
        fx.ta_mtk,
        fx.u_teacher,
        "2026-10-01T00:00:00Z",
        w.clone(),
        json!([sub_row(fx.enr_ali, item_mtk, "ASAS", 50.0)]),
    )
    .await?;
    seed_submission(
        pool,
        fx.ta_mtk,
        fx.u_teacher,
        "2026-10-02T00:00:00Z",
        w.clone(),
        json!([
            sub_row(fx.enr_ali, item_mtk, "ASAS", 80.0),
            sub_row(fx.enr_budi, item_mtk, "ASAS", 90.0),
        ]),
    )
    .await?;
    seed_submission(
        pool,
        fx.ta_qh,
        fx.u_teacher,
        "2026-10-02T00:00:00Z",
        w,
        json!([
            sub_row(fx.enr_ali, item_qh, "ASAS", 90.0),
            sub_row(fx.enr_budi, item_qh, "ASAS", 80.0),
        ]),
    )
    .await?;
    sqlx::query(
        "INSERT INTO attendances (enrollment_id, date, status) \
         VALUES ($1, '2026-09-01', 'SICK'), ($1, '2026-09-02', 'ABSENT')",
    )
    .bind(fx.enr_ali)
    .execute(pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn ledger_reads_only_latest_submissions_orders_subjects_ranks_and_print_header(
    pool: PgPool,
) -> TestResult {
    let fx = setup_fixture(pool.clone()).await?;
    seed_ledger_rows(&pool, &fx).await?;
    let url = format!("/homeroom/classrooms/{}/ledger", fx.room_a);
    let (st_403, _) = get(&fx.ctx.app, &url, Some("other")).await?;
    assert_eq!(st_403, StatusCode::FORBIDDEN);

    let (st, body) = get(&fx.ctx.app, &url, Some("homeroom")).await?;
    assert_eq!(st, StatusCode::OK);
    let data = &body["data"];
    assert_eq!(data["className"], "Kelas VII-A");
    assert_eq!(data["semesterName"], "Ganjil");
    assert_eq!(data["academicYearName"], "2026/2027");
    assert_eq!(data["school"]["name"], "MTs Persis 241 Al-Ikhlash");
    assert_eq!(
        data["school"]["addressLines"],
        json!(["Jl. Raya Cisurupan No. 1, Garut, 44163"])
    );
    let subject_names: Vec<&str> = data["subjects"]
        .as_array()
        .ok_or("subjects array")?
        .iter()
        .filter_map(|s| s["name"].as_str())
        .collect();
    assert_eq!(
        subject_names,
        vec!["Al-Qur'an Hadits", "Matematika", "Nahwu Shorof"]
    );
    assert_eq!(data["subjects"][0]["group"], "Pendidikan Agama Islam");
    assert!(data["subjects"][1]["group"].is_null());
    assert_eq!(data["subjects"][2]["group"], "Mapel Kepesantrenan");
    assert_ledger_students(data, fx.sub_custom)
}

fn assert_ledger_students(data: &Value, sub_custom: Uuid) -> TestResult {
    let students = data["students"].as_array().ok_or("students array")?;
    assert_eq!(students[0]["studentName"], "Ali");
    assert_eq!(students[0]["total"], 170.0);
    assert_eq!(students[0]["average"], 85.0);
    assert_eq!(students[0]["rank"], 1);
    assert_eq!(
        students[0]["absence"],
        json!({ "sickDays": 1, "excusedDays": 0, "absentDays": 1 })
    );
    assert!(students[0]["scores"].get(sub_custom.to_string()).is_none());
    assert_eq!(students[1]["studentName"], "Budi");
    assert_eq!(students[1]["average"], 85.0);
    assert_eq!(students[1]["rank"], 1);
    assert_eq!(students[2]["studentName"], "Cici");
    assert!(students[2]["average"].is_null());
    assert!(students[2]["rank"].is_null());
    Ok(())
}

async fn seed_final_scores_data(pool: &PgPool, fx: &Fixture) -> Result<(Uuid, Uuid), sqlx::Error> {
    seed_weight(pool, fx.ta_mtk, "DAILY", 40.0).await?;
    seed_weight(pool, fx.ta_mtk, "FINAL", 60.0).await?;
    let mtk_daily = seed_item(pool, fx.ta_mtk, "UH 1", "DAILY", 1.0, 100.0).await?;
    let mtk_final = seed_item(pool, fx.ta_mtk, "ASAS", "FINAL", 1.0, 100.0).await?;
    let qh_final = seed_item(pool, fx.ta_qh, "ASAS QH", "FINAL", 1.0, 100.0).await?;
    seed_score(pool, fx.enr_ali, mtk_daily, 80.0, None).await?;
    seed_score(pool, fx.enr_ali, mtk_final, 60.0, Some(90.0)).await?;
    seed_score(pool, fx.enr_budi, mtk_daily, 70.0, None).await?;
    seed_score(pool, fx.enr_ali, qh_final, 85.0, None).await?;
    seed_submission(
        pool,
        fx.ta_qh,
        fx.u_teacher,
        "2026-10-05T04:00:00Z",
        json!([]),
        json!([sub_row(fx.enr_ali, qh_final, "ASAS QH", 88.0)]),
    )
    .await?;
    Ok((mtk_daily, mtk_final))
}

#[sqlx::test(migrations = "./migrations")]
async fn final_scores_classrooms_and_scopes_for_teacher_homeroom_and_subject_print(
    pool: PgPool,
) -> TestResult {
    let fx = setup_fixture(pool.clone()).await?;
    seed_final_scores_data(&pool, &fx).await?;

    let (st_t_cls, t_cls) = get(&fx.ctx.app, "/final-scores/classrooms", Some("teacher")).await?;
    assert_eq!(st_t_cls, StatusCode::OK);
    assert_eq!(t_cls["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(t_cls["data"][0]["id"], fx.room_a.to_string());

    let (st_a_cls, a_cls) = get(&fx.ctx.app, "/final-scores/classrooms", Some("admin")).await?;
    assert_eq!(st_a_cls, StatusCode::OK);
    assert_eq!(a_cls["data"].as_array().map(Vec::len), Some(3));

    let url = format!("/final-scores/classrooms/{}", fx.room_a);
    let (st_t, t_body) = get(&fx.ctx.app, &url, Some("teacher")).await?;
    assert_eq!(st_t, StatusCode::OK);
    assert_eq!(t_body["data"]["className"], "Kelas VII-A");
    assert_eq!(
        t_body["data"]["school"]["name"],
        "MTs Persis 241 Al-Ikhlash"
    );
    let t_subs = t_body["data"]["subjects"].as_array().ok_or("subjects")?;
    assert_eq!(t_subs.len(), 1);
    assert_eq!(t_subs[0]["subjectId"], fx.sub_mtk.to_string());
    assert_eq!(t_subs[0]["teachingAssignmentId"], fx.ta_mtk.to_string());
    assert_eq!(t_subs[0]["canEditManual"], true);
    assert_eq!(t_subs[0]["submissionStatus"], "NOT_SUBMITTED");
    let ali = &t_subs[0]["students"][0];
    assert_eq!(ali["summative"], 80);
    assert_eq!(ali["sas"], 90);
    assert_eq!(ali["weights"], json!({ "summative": 40.0, "sas": 60.0 }));
    assert_eq!(ali["score"], 86.0);
    assert_eq!(ali["items"][0]["name"], "ASAS");
    assert_eq!(ali["items"][0]["value"], 90);
    assert_eq!(ali["items"][0]["adjusted"], true);
    assert_eq!(ali["items"][0]["originalScore"], 60.0);
    assert!(ali["items"][0].get("weight").is_none());
    assert_eq!(ali["items"][1]["name"], "UH 1");
    assert_eq!(ali["items"][1]["value"], 80);
    assert_eq!(ali["items"][1]["adjusted"], false);
    let budi = &t_subs[0]["students"][1];
    assert_eq!(budi["summative"], 70);
    assert_eq!(budi["sas"], 0);
    assert_eq!(budi["score"], 28.0);
    assert_eq!(budi["items"].as_array().map(Vec::len), Some(2));
    assert_eq!(budi["items"][0]["name"], "ASAS");
    assert!(budi["items"][0]["score"].is_null());
    assert_eq!(budi["items"][0]["value"], 0);
    assert_eq!(budi["items"][1]["score"], 70.0);
    assert_eq!(budi["items"][1]["value"], 70);
    let cici = &t_subs[0]["students"][2];
    assert!(cici["summative"].is_null());
    assert!(cici["sas"].is_null());
    assert_eq!(cici["weights"], json!({ "summative": 60.0, "sas": 40.0 }));
    assert_eq!(cici["items"], json!([]));

    assert_homeroom_and_subject_print(&fx, &url).await?;
    Ok(())
}

async fn assert_homeroom_and_subject_print(fx: &Fixture, class_url: &str) -> TestResult {
    let (st_hr, hr_body) = get(&fx.ctx.app, class_url, Some("homeroom")).await?;
    assert_eq!(st_hr, StatusCode::OK);
    let hr_subs = hr_body["data"]["subjects"].as_array().ok_or("subjects")?;
    assert_eq!(hr_subs.len(), 3);
    let places = &hr_body["data"]["subjectPlacements"];
    assert_eq!(places[0]["subjectId"], fx.sub_qh.to_string());
    assert_eq!(places[2]["parentLabel"], "Mapel Kepesantrenan");
    let qh = hr_subs
        .iter()
        .find(|s| s["subjectId"] == fx.sub_qh.to_string())
        .ok_or("qh")?;
    assert_eq!(qh["canEditManual"], false);
    assert_eq!(qh["submissionStatus"], "SUBMITTED");
    assert_eq!(qh["submission"]["submittedByName"], "Ustadz Ahmad");
    assert_eq!(qh["students"][0]["score"], 88.0);
    let mtk = hr_subs
        .iter()
        .find(|s| s["subjectId"] == fx.sub_mtk.to_string())
        .ok_or("mtk")?;
    assert!(mtk["submission"].is_null());
    assert!(mtk["students"][0]["score"].is_null());
    assert_subject_print_endpoint(fx, class_url).await
}

async fn assert_subject_print_endpoint(fx: &Fixture, class_url: &str) -> TestResult {
    let sub_mtk_url = format!("{class_url}/subjects/{}", fx.sub_mtk);
    let sub_qh_url = format!("{class_url}/subjects/{}", fx.sub_qh);
    let (st_ok, print_body) = get(&fx.ctx.app, &sub_mtk_url, Some("teacher")).await?;
    assert_eq!(st_ok, StatusCode::OK);
    assert_eq!(print_body["data"]["className"], "Kelas VII-A");
    assert_eq!(print_body["data"]["semesterName"], "Ganjil");
    assert_eq!(print_body["data"]["academicYearName"], "2026/2027");
    assert_eq!(
        print_body["data"]["subject"]["subjectId"],
        fx.sub_mtk.to_string()
    );
    let (st_404_scope, _) = get(&fx.ctx.app, &sub_qh_url, Some("teacher")).await?;
    assert_eq!(st_404_scope, StatusCode::NOT_FOUND);
    let (st_404_unknown, _) = get(
        &fx.ctx.app,
        &format!("{class_url}/subjects/{}", Uuid::new_v4()),
        Some("homeroom"),
    )
    .await?;
    assert_eq!(st_404_unknown, StatusCode::NOT_FOUND);
    Ok(())
}

async fn assert_manual_rejects_other_semester(fx: &Fixture, manual_url: &str) -> TestResult {
    let enr_other_sem = Uuid::new_v4();
    {
        let mut world = fx.ctx.world.write().await;
        world.enrollments.insert(
            enr_other_sem,
            make_enrollment(
                enr_other_sem,
                fx.room_a,
                fx.sem_even,
                Uuid::new_v4(),
                "Other Sem",
                "9009",
            ),
        );
    }
    let (st_wrong_sem, _) = put(
        &fx.ctx.app,
        manual_url,
        Some("teacher"),
        json!({ "scores": [{ "enrollmentId": enr_other_sem, "score": 85 }] }),
    )
    .await?;
    assert_eq!(st_wrong_sem, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn assert_manual_rejections(fx: &Fixture, manual_url: &str) -> TestResult {
    let (st_403, _) = put(
        &fx.ctx.app,
        manual_url,
        Some("homeroom"),
        json!({ "scores": [{ "enrollmentId": fx.enr_ali, "score": 95 }] }),
    )
    .await?;
    assert_eq!(st_403, StatusCode::FORBIDDEN);
    let (st_404, _) = put(
        &fx.ctx.app,
        &format!(
            "/final-scores/classrooms/{}/subjects/{}/manual",
            fx.room_a,
            Uuid::new_v4()
        ),
        Some("teacher"),
        json!({ "scores": [{ "enrollmentId": fx.enr_ali, "score": 95 }] }),
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    let (st_bad, _) = put(
        &fx.ctx.app,
        manual_url,
        Some("teacher"),
        json!({ "scores": [{ "enrollmentId": fx.enr_ali, "score": 105 }] }),
    )
    .await?;
    assert_eq!(st_bad, StatusCode::BAD_REQUEST);
    assert_manual_rejects_other_semester(fx, manual_url).await
}

#[sqlx::test(migrations = "./migrations")]
async fn manual_override_writes_reuses_and_clears_final_override_item(pool: PgPool) -> TestResult {
    let fx = setup_fixture(pool.clone()).await?;
    let item = seed_item(&pool, fx.ta_mtk, "UH 1", "DAILY", 1.0, 100.0).await?;
    seed_score(&pool, fx.enr_ali, item, 70.0, None).await?;
    let manual_url = format!(
        "/final-scores/classrooms/{}/subjects/{}/manual",
        fx.room_a, fx.sub_mtk
    );
    assert_manual_rejections(&fx, &manual_url).await?;

    let (st_set, _) = put(
        &fx.ctx.app,
        &manual_url,
        Some("teacher"),
        json!({ "scores": [{ "enrollmentId": fx.enr_ali, "score": 95.5 }] }),
    )
    .await?;
    assert_eq!(st_set, StatusCode::NO_CONTENT);
    let subject_url = format!(
        "/final-scores/classrooms/{}/subjects/{}",
        fx.room_a, fx.sub_mtk
    );
    let (_, after_set) = get(&fx.ctx.app, &subject_url, Some("teacher")).await?;
    let ali = &after_set["data"]["subject"]["students"][0];
    assert_eq!(ali["score"], 96.0);
    assert_eq!(ali["manualScore"], 95.5);
    assert_eq!(ali["calculatedScore"], 70.0);
    assert_eq!(ali["items"].as_array().map(Vec::len), Some(1));

    let (st_clear, _) = put(
        &fx.ctx.app,
        &manual_url,
        Some("teacher"),
        json!({ "scores": [{ "enrollmentId": fx.enr_ali, "score": null }] }),
    )
    .await?;
    assert_eq!(st_clear, StatusCode::NO_CONTENT);
    let override_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM assessment_items \
         WHERE teaching_assignment_id = $1 AND is_final_override = TRUE AND deleted_at IS NULL",
    )
    .bind(fx.ta_mtk)
    .fetch_one(&pool)
    .await?;
    assert_eq!(override_count, 1);
    let (_, after_clear) = get(&fx.ctx.app, &subject_url, Some("teacher")).await?;
    let ali_cleared = &after_clear["data"]["subject"]["students"][0];
    assert!(ali_cleared["manualScore"].is_null());
    assert_eq!(ali_cleared["score"], 70.0);
    let recorded = common::recorded_actions(&fx.ctx.server).await?;
    assert_eq!(recorded, ["student-scores.save-final"; 2]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn submit_scores_snapshots_active_preserves_inactive_and_resets_has_unsent_changes(
    pool: PgPool,
) -> TestResult {
    let fx = setup_fixture(pool.clone()).await?;
    seed_weight(&pool, fx.ta_mtk, "FINAL", 100.0).await?;
    let item = seed_item(&pool, fx.ta_mtk, "ASAS", "FINAL", 1.0, 100.0).await?;
    seed_score(&pool, fx.enr_ali, item, 80.0, None).await?;
    seed_score(&pool, fx.enr_budi, item, 75.0, None).await?;

    let submit_url = format!(
        "/final-scores/classrooms/{}/subjects/{}/submissions",
        fx.room_a, fx.sub_mtk
    );
    let subject_url = format!(
        "/final-scores/classrooms/{}/subjects/{}",
        fx.room_a, fx.sub_mtk
    );

    let (st_403, _) = post_empty(&fx.ctx.app, &submit_url, Some("homeroom")).await?;
    assert_eq!(st_403, StatusCode::FORBIDDEN);

    let (st_400_empty, _) = post_empty(
        &fx.ctx.app,
        &format!(
            "/final-scores/classrooms/{}/subjects/{}/submissions",
            fx.room_empty, fx.sub_mtk
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(st_400_empty, StatusCode::NOT_FOUND);

    let (st_201, sub_body) = post_empty(&fx.ctx.app, &submit_url, Some("teacher")).await?;
    assert_eq!(st_201, StatusCode::CREATED);
    assert!(sub_body["data"]["submittedAt"].is_string());

    let (_, sent) = get(&fx.ctx.app, &subject_url, Some("teacher")).await?;
    assert_eq!(sent["data"]["subject"]["submissionStatus"], "SUBMITTED");
    assert_eq!(
        sent["data"]["subject"]["submission"]["submittedByName"],
        "Ustadz Ahmad"
    );

    assert_inactive_student_preserved(&pool, &fx, item, &submit_url, &subject_url).await?;
    let recorded = common::recorded_actions(&fx.ctx.server).await?;
    assert_eq!(recorded, ["student-scores.submit"; 2]);
    Ok(())
}

async fn assert_latest_snapshot_has_active_and_inactive(
    pool: &PgPool,
    fx: &Fixture,
    item: Uuid,
) -> TestResult {
    let latest_rows: Value = sqlx::query_scalar(
        "SELECT rows FROM score_submissions \
         WHERE teaching_assignment_id = $1 \
         ORDER BY submitted_at DESC, id DESC LIMIT 1",
    )
    .bind(fx.ta_mtk)
    .fetch_one(pool)
    .await?;
    let rows = latest_rows.as_array().ok_or("rows array")?;
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .any(|r| r["enrollmentId"] == fx.enr_ali.to_string() && r["score"] == 92.0)
    );
    assert!(
        rows.iter()
            .any(|r| r["enrollmentId"] == fx.enr_budi.to_string() && r["score"] == 75.0)
    );
    sqlx::query("UPDATE assessment_items SET deleted_at = now() WHERE id = $1")
        .bind(item)
        .execute(pool)
        .await?;
    let ledger_url = format!("/homeroom/classrooms/{}/ledger", fx.room_a);
    let (st_leg, leg_body) = get(&fx.ctx.app, &ledger_url, Some("homeroom")).await?;
    assert_eq!(st_leg, StatusCode::OK);
    assert_eq!(
        leg_body["data"]["students"][0]["scores"][fx.sub_mtk.to_string()],
        92.0
    );
    Ok(())
}

async fn assert_inactive_student_preserved(
    pool: &PgPool,
    fx: &Fixture,
    item: Uuid,
    submit_url: &str,
    subject_url: &str,
) -> TestResult {
    {
        let mut world = fx.ctx.world.write().await;
        world.enrollments.remove(&fx.enr_budi);
    }
    let (_, left) = get(&fx.ctx.app, subject_url, Some("teacher")).await?;
    assert_eq!(left["data"]["subject"]["submissionStatus"], "SUBMITTED");
    sqlx::query(
        "UPDATE student_scores SET score = 92.0 WHERE enrollment_id = $1 AND assessment_item_id = $2",
    )
    .bind(fx.enr_ali)
    .bind(item)
    .execute(pool)
    .await?;
    let (_, edited) = get(&fx.ctx.app, subject_url, Some("teacher")).await?;
    assert_eq!(edited["data"]["subject"]["submissionStatus"], "OUTDATED");
    let (st_resubmit, _) = post_empty(&fx.ctx.app, submit_url, Some("teacher")).await?;
    assert_eq!(st_resubmit, StatusCode::CREATED);
    let (_, resent) = get(&fx.ctx.app, subject_url, Some("teacher")).await?;
    assert_eq!(resent["data"]["subject"]["submissionStatus"], "SUBMITTED");
    assert_latest_snapshot_has_active_and_inactive(pool, fx, item).await?;
    assert_empty_classroom_submit_rejected(fx).await
}

async fn assert_empty_classroom_submit_rejected(fx: &Fixture) -> TestResult {
    let empty_ta = Uuid::new_v4();
    {
        let mut world = fx.ctx.world.write().await;
        world.teaching_assignments.insert(
            empty_ta,
            TeachingAssignmentDetail {
                id: empty_ta,
                employee_id: Uuid::new_v4(),
                classroom_id: fx.room_empty,
                subject_id: fx.sub_mtk,
                semester_id: fx.sem_odd,
                subject_code: Some("MTK".to_owned()),
                subject_name: "Matematika".to_owned(),
                classroom_code: "VII-C".to_owned(),
                classroom_name: Some("Kelas VII-C".to_owned()),
                classroom_grade_id: fx.grade_id,
                classroom_academic_year_id: Uuid::new_v4(),
                passing_score: Some(75),
                employee_user_id: None,
            },
        );
    }
    let (st_no_students, _) = post_empty(
        &fx.ctx.app,
        &format!(
            "/final-scores/classrooms/{}/subjects/{}/submissions",
            fx.room_empty, fx.sub_mtk
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(st_no_students, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn operator_sees_live_draft_only_for_own_subjects_and_submitted_for_others(
    pool: PgPool,
) -> TestResult {
    let fx = setup_fixture(pool.clone()).await?;
    seed_final_scores_data(&pool, &fx).await?;
    let url = format!("/final-scores/classrooms/{}", fx.room_a);
    let (st, body) = get(&fx.ctx.app, &url, Some("operator-teacher")).await?;
    assert_eq!(st, StatusCode::OK);
    let subs = body["data"]["subjects"].as_array().ok_or("subjects")?;
    assert_eq!(subs.len(), 3);
    let qh = subs
        .iter()
        .find(|s| s["subjectId"] == fx.sub_qh.to_string())
        .ok_or("qh")?;
    assert_eq!(qh["teachingAssignmentId"], fx.ta_qh.to_string());
    assert_eq!(qh["canEditManual"], false);
    assert_eq!(qh["submissionStatus"], "SUBMITTED");
    assert_eq!(qh["students"][0]["score"], 88.0);
    let mtk = subs
        .iter()
        .find(|s| s["subjectId"] == fx.sub_mtk.to_string())
        .ok_or("mtk")?;
    assert_eq!(mtk["teachingAssignmentId"], fx.ta_mtk.to_string());
    assert_eq!(mtk["canEditManual"], true);
    assert_eq!(mtk["submissionStatus"], "NOT_SUBMITTED");
    assert_eq!(mtk["students"][0]["score"], 86.0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn ledger_counts_missing_subject_as_zero_in_class_average_and_rank(
    pool: PgPool,
) -> TestResult {
    let fx = setup_fixture(pool.clone()).await?;
    let item_mtk = seed_item(&pool, fx.ta_mtk, "ASAS", "FINAL", 1.0, 100.0).await?;
    let item_qh = seed_item(&pool, fx.ta_qh, "ASAS", "FINAL", 1.0, 100.0).await?;
    let item_c = seed_item(&pool, fx.ta_custom, "ASAS", "FINAL", 1.0, 100.0).await?;
    let w = json!([{ "type": "FINAL", "weight": 100.0 }]);
    seed_submission(
        &pool,
        fx.ta_mtk,
        fx.u_teacher,
        "2026-10-02T00:00:00Z",
        w.clone(),
        json!([
            sub_row(fx.enr_ali, item_mtk, "ASAS", 88.0),
            sub_row(fx.enr_budi, item_mtk, "ASAS", 88.0),
        ]),
    )
    .await?;
    seed_submission(
        &pool,
        fx.ta_qh,
        fx.u_teacher,
        "2026-10-02T00:00:00Z",
        w.clone(),
        json!([
            sub_row(fx.enr_ali, item_qh, "ASAS", 88.0),
            sub_row(fx.enr_budi, item_qh, "ASAS", 88.0),
        ]),
    )
    .await?;
    seed_submission(
        &pool,
        fx.ta_custom,
        fx.u_teacher,
        "2026-10-02T00:00:00Z",
        w,
        json!([sub_row(fx.enr_ali, item_c, "ASAS", 84.0)]),
    )
    .await?;
    let url = format!("/homeroom/classrooms/{}/ledger", fx.room_a);
    let (st, body) = get(&fx.ctx.app, &url, Some("homeroom")).await?;
    assert_eq!(st, StatusCode::OK);
    let students = body["data"]["students"].as_array().ok_or("students")?;
    assert_eq!(students[0]["average"], 86.67);
    assert_eq!(students[0]["rank"], 1);
    assert_eq!(students[1]["average"], 58.67);
    assert_eq!(students[1]["rank"], 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn homeroom_lock_blocks_writes_and_final_scores_exposes_teacher_name_and_competency(
    pool: PgPool,
) -> TestResult {
    let fx = setup_fixture(pool.clone()).await?;
    seed_final_scores_data(&pool, &fx).await?;

    let mine_url = "/homeroom/classrooms?mineOnly=true";
    for (token, expected) in [("admin", 0), ("homeroom", 1)] {
        let (status, mine) = get(&fx.ctx.app, mine_url, Some(token)).await?;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(mine["data"].as_array().map(Vec::len), Some(expected));
    }

    let fs_url = format!("/final-scores/classrooms/{}", fx.room_a);
    let (st_fs, fs_body) = get(&fx.ctx.app, &fs_url, Some("homeroom")).await?;
    assert_eq!(st_fs, StatusCode::OK);
    assert_eq!(fs_body["data"]["isLocked"], false);
    let subs = fs_body["data"]["subjects"].as_array().ok_or("subjects")?;
    let mtk = subs
        .iter()
        .find(|s| s["subjectId"] == fx.sub_mtk.to_string())
        .ok_or("mtk")?;
    assert_eq!(mtk["teacherName"], "Ustadz Ahmad");

    let (st_t, t_body) = get(&fx.ctx.app, &fs_url, Some("teacher")).await?;
    assert_eq!(st_t, StatusCode::OK);
    assert!(
        t_body["data"]["subjects"][0]["students"][0]["competency"]
            .as_str()
            .is_some_and(|text| text.contains("UH 1"))
    );

    let lock_url = format!("/homeroom/classrooms/{}/lock", fx.room_a);
    let (st_lock_no_perm, _) = post_empty(&fx.ctx.app, &lock_url, Some("teacher")).await?;
    assert_eq!(st_lock_no_perm, StatusCode::FORBIDDEN);
    let (st_lock_other, _) = post_empty(&fx.ctx.app, &lock_url, Some("other")).await?;
    assert_eq!(st_lock_other, StatusCode::FORBIDDEN);
    let (st_lock, lock_body) = post_empty(&fx.ctx.app, &lock_url, Some("homeroom")).await?;
    assert_eq!(st_lock, StatusCode::OK);
    assert_eq!(lock_body["data"]["locked"], true);

    let (st_fs_locked, fs_locked) = get(&fx.ctx.app, &fs_url, Some("homeroom")).await?;
    assert_eq!(st_fs_locked, StatusCode::OK);
    assert_eq!(fs_locked["data"]["isLocked"], true);

    let (st_submit_blocked, _) = post_empty(
        &fx.ctx.app,
        &format!("{fs_url}/subjects/{}/submissions", fx.sub_mtk),
        Some("teacher"),
    )
    .await?;
    assert_eq!(st_submit_blocked, StatusCode::CONFLICT);

    let (st_save_blocked, _) = put(
        &fx.ctx.app,
        &format!("/homeroom/classrooms/{}/data", fx.room_a),
        Some("homeroom"),
        json!({ "students": [{ "enrollmentId": fx.enr_ali, "sickDays": 1 }] }),
    )
    .await?;
    assert_eq!(st_save_blocked, StatusCode::CONFLICT);

    let unlock_url = format!("/homeroom/classrooms/{}/unlock", fx.room_a);
    let (st_unlock_no_perm, _) = post_empty(&fx.ctx.app, &unlock_url, Some("teacher")).await?;
    assert_eq!(st_unlock_no_perm, StatusCode::FORBIDDEN);
    let (st_unlock_other, _) = post_empty(&fx.ctx.app, &unlock_url, Some("other")).await?;
    assert_eq!(st_unlock_other, StatusCode::FORBIDDEN);
    let (st_unlock, unlock_body) = post_empty(&fx.ctx.app, &unlock_url, Some("homeroom")).await?;
    assert_eq!(st_unlock, StatusCode::OK);
    assert_eq!(unlock_body["data"]["locked"], false);

    let (st_save_ok, _) = put(
        &fx.ctx.app,
        &format!("/homeroom/classrooms/{}/data", fx.room_a),
        Some("homeroom"),
        json!({ "students": [{ "enrollmentId": fx.enr_ali, "sickDays": 1 }] }),
    )
    .await?;
    assert_eq!(st_save_ok, StatusCode::OK);
    let recorded = common::recorded_actions(&fx.ctx.server).await?;
    assert_eq!(
        recorded,
        [
            "report-cards.publish-bulk",
            "homeroom-records.lock",
            "report-cards.unpublish-bulk",
            "homeroom-records.unlock"
        ]
    );
    Ok(())
}
