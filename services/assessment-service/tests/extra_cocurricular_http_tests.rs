mod common;
#[path = "extra_cocurricular_http_tests/helpers.rs"]
mod helpers;

use assessment_service::openapi::build_openapi_document;
use assessment_service::platform::academic_lookup::ExtracurricularRoster;
use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use helpers::{
    ExtraCocurrWorld, TestCtx, del, get, make_classroom, make_enrollment, patch, post, put,
    register_semester, setup_app,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const EXTRA_READ: &[&str] = &["extracurricular-scores.read"];
const EXTRA_SUPERVISOR: &[&str] = &[
    "extracurricular-scores.read",
    "extracurricular-scores.manage",
];
const EXTRA_ADMIN: &[&str] = &[
    "extracurricular-scores.read",
    "extracurricular-scores.manage",
    "extracurricular-scores.manage-all",
];

const COCURR_READ: &[&str] = &["cocurricular-scores.read"];
const COCURR_TEACHER: &[&str] = &["cocurricular-scores.read", "cocurricular-scores.manage"];
const COCURR_ADMIN: &[&str] = &[
    "cocurricular-scores.read",
    "cocurricular-scores.manage",
    "cocurricular-scores.manage-all",
];

struct ExtraFixture {
    ctx: TestCtx,
    sem_active: Uuid,
    sem_other: Uuid,
    extra_pramuka: Uuid,
    enr_zaki: Uuid,
    enr_ahmad: Uuid,
    enr_budi: Uuid,
}

struct ExtraIds {
    sem_active: Uuid,
    sem_other: Uuid,
    extra_pramuka: Uuid,
    emp_sup: Uuid,
    emp_other: Uuid,
    enr_zaki: Uuid,
    enr_ahmad: Uuid,
    enr_budi: Uuid,
}

fn insert_extra_enrollments(
    world: &mut ExtraCocurrWorld,
    ids: &ExtraIds,
    room_two: Uuid,
    room_ten: Uuid,
) {
    for (id, room, name, nis, nisn) in [
        (ids.enr_zaki, room_ten, "Zaki", "002", "9002"),
        (ids.enr_ahmad, room_two, "Ahmad", "001", "9001"),
        (ids.enr_budi, room_two, "Budi", "003", "9003"),
    ] {
        world.enrollments.insert(
            id,
            make_enrollment(id, room, ids.sem_active, name, nis, nisn, "MALE"),
        );
    }
}

fn populate_extra_world(ids: &ExtraIds) -> ExtraCocurrWorld {
    let (ay_id, grade_id) = (Uuid::new_v4(), Uuid::new_v4());
    let (room_two, room_ten) = (Uuid::new_v4(), Uuid::new_v4());
    let mut world = ExtraCocurrWorld::default();
    register_semester(&mut world, ids.sem_active, ay_id, "Ganjil", true);
    register_semester(&mut world, ids.sem_other, ay_id, "Genap", false);
    let (summary_two, _) = make_classroom(room_two, "VII-2", grade_id, "Kelas 7", 7);
    let (summary_ten, _) = make_classroom(room_ten, "VII-10", grade_id, "Kelas 7", 7);
    world.classrooms.insert(room_two, summary_two);
    world.classrooms.insert(room_ten, summary_ten);
    insert_extra_enrollments(&mut world, ids, room_two, room_ten);
    world.rosters_by_semester.insert(
        ids.sem_active,
        vec![
            ExtracurricularRoster {
                id: ids.extra_pramuka,
                name: "Pramuka".to_owned(),
                supervisor_employee_id: Some(ids.emp_sup),
                enrollment_ids: vec![ids.enr_zaki, ids.enr_ahmad],
            },
            ExtracurricularRoster {
                id: Uuid::new_v4(),
                name: "Silat".to_owned(),
                supervisor_employee_id: Some(ids.emp_other),
                enrollment_ids: vec![ids.enr_budi],
            },
        ],
    );
    world
}

async fn setup_extra_fixture(pool: PgPool) -> Result<ExtraFixture, Box<dyn std::error::Error>> {
    let ids = ExtraIds {
        sem_active: Uuid::new_v4(),
        sem_other: Uuid::new_v4(),
        extra_pramuka: Uuid::new_v4(),
        emp_sup: Uuid::new_v4(),
        emp_other: Uuid::new_v4(),
        enr_zaki: Uuid::new_v4(),
        enr_ahmad: Uuid::new_v4(),
        enr_budi: Uuid::new_v4(),
    };
    let (u_sup, u_other, u_read, u_admin) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let mut world = populate_extra_world(&ids);
    world.employee_by_user.insert(u_sup, ids.emp_sup);
    world.employee_by_user.insert(u_other, ids.emp_other);
    let identity = MockIdentityPort::new()
        .with_user("supervisor", u_sup, EXTRA_SUPERVISOR)
        .with_user("other-teacher", u_other, EXTRA_SUPERVISOR)
        .with_user("reader", u_read, EXTRA_READ)
        .with_user("admin", u_admin, EXTRA_ADMIN)
        .with_user("no-perms", Uuid::new_v4(), &[]);
    let ctx = setup_app(pool, world, identity).await?;
    Ok(ExtraFixture {
        ctx,
        sem_active: ids.sem_active,
        sem_other: ids.sem_other,
        extra_pramuka: ids.extra_pramuka,
        enr_zaki: ids.enr_zaki,
        enr_ahmad: ids.enr_ahmad,
        enr_budi: ids.enr_budi,
    })
}

struct CocurrFixture {
    ctx: TestCtx,
    room_alpha: Uuid,
    room_beta: Uuid,
    emp_first: Uuid,
    emp_second: Uuid,
    enr_siti: Uuid,
    enr_budi: Uuid,
    enr_aisyah: Uuid,
}

fn populate_cocurr_world(
    sem_active: Uuid,
    room_alpha: Uuid,
    room_beta: Uuid,
    emp_homeroom: Uuid,
    enr_siti: Uuid,
    enr_budi: Uuid,
    enr_aisyah: Uuid,
) -> ExtraCocurrWorld {
    let (ay_id, grade_id) = (Uuid::new_v4(), Uuid::new_v4());
    let mut world = ExtraCocurrWorld::default();
    register_semester(&mut world, sem_active, ay_id, "Ganjil", true);
    let (alpha_summary, alpha_room) = make_classroom(room_alpha, "VII-10", grade_id, "Kelas 7", 7);
    let (beta_summary, beta_room) = make_classroom(room_beta, "VII-2", grade_id, "Kelas 7", 7);
    world.classrooms.insert(room_alpha, alpha_summary);
    world.classrooms.insert(room_beta, beta_summary);
    world
        .academic_year_classrooms
        .insert(ay_id, vec![alpha_room.clone(), beta_room]);
    world
        .supervised_by_employee
        .insert((emp_homeroom, sem_active), vec![alpha_room]);
    world.enrollments.insert(
        enr_siti,
        make_enrollment(
            enr_siti, room_alpha, sem_active, "Siti", "101", "8101", "FEMALE",
        ),
    );
    world.enrollments.insert(
        enr_budi,
        make_enrollment(
            enr_budi, room_beta, sem_active, "Budi", "202", "8202", "MALE",
        ),
    );
    world.enrollments.insert(
        enr_aisyah,
        make_enrollment(
            enr_aisyah, room_beta, sem_active, "Aisyah", "201", "8201", "FEMALE",
        ),
    );
    world
}

fn build_cocurr_identity(
    world: &mut ExtraCocurrWorld,
    emp_homeroom: Uuid,
    emp_first: Uuid,
    emp_second: Uuid,
) -> MockIdentityPort {
    let (u_hr, u_first, u_second, u_out, u_admin) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    world.employee_by_user.insert(u_hr, emp_homeroom);
    world.employee_by_user.insert(u_first, emp_first);
    world.employee_by_user.insert(u_second, emp_second);
    world.employee_by_user.insert(u_out, Uuid::new_v4());
    world.existing_employees.insert(emp_homeroom);
    world.existing_employees.insert(emp_first);
    world.existing_employees.insert(emp_second);
    MockIdentityPort::new()
        .with_user("homeroom", u_hr, COCURR_TEACHER)
        .with_user("teacher1", u_first, COCURR_TEACHER)
        .with_user("teacher2", u_second, COCURR_TEACHER)
        .with_user("outsider", u_out, COCURR_READ)
        .with_user("admin", u_admin, COCURR_ADMIN)
        .with_user("no-perms", Uuid::new_v4(), &[])
}

async fn setup_cocurr_fixture(pool: PgPool) -> Result<CocurrFixture, Box<dyn std::error::Error>> {
    let (sem_active, room_alpha, room_beta) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (enr_siti, enr_budi, enr_aisyah) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (emp_homeroom, emp_first, emp_second) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let mut world = populate_cocurr_world(
        sem_active,
        room_alpha,
        room_beta,
        emp_homeroom,
        enr_siti,
        enr_budi,
        enr_aisyah,
    );
    let identity = build_cocurr_identity(&mut world, emp_homeroom, emp_first, emp_second);
    let ctx = setup_app(pool, world, identity).await?;
    Ok(CocurrFixture {
        ctx,
        room_alpha,
        room_beta,
        emp_first,
        emp_second,
        enr_siti,
        enr_budi,
        enr_aisyah,
    })
}

#[test]
fn openapi_registers_extracurricular_and_cocurricular_operations() -> TestResult {
    let doc = build_openapi_document();
    let val = serde_json::to_value(&doc)?;
    let paths = val
        .get("paths")
        .and_then(Value::as_object)
        .ok_or("missing openapi paths")?;
    let expected = [
        ("/extracurricular-scores", &["get"][..]),
        ("/extracurricular-scores/{id}", &["get", "put"][..]),
        ("/cocurricular-scores/dimensions", &["get"][..]),
        ("/cocurricular-scores/classrooms", &["get"][..]),
        (
            "/cocurricular-scores/classrooms/{classroomId}",
            &["get"][..],
        ),
        (
            "/cocurricular-scores/classrooms/{classroomId}/activities",
            &["post"][..],
        ),
        (
            "/cocurricular-scores/activities/{id}",
            &["patch", "delete"][..],
        ),
        ("/cocurricular-scores/activities/{id}/scores", &["put"][..]),
        (
            "/cocurricular-scores/classrooms/{classroomId}/teachers",
            &["get", "put"][..],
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
async fn extracurricular_list_scopes_counts_and_can_manage(pool: PgPool) -> TestResult {
    let fx = setup_extra_fixture(pool.clone()).await?;
    let (st_unauth, _) = get(&fx.ctx.app, "/extracurricular-scores", None).await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);
    let (st_forb, _) = get(&fx.ctx.app, "/extracurricular-scores", Some("no-perms")).await?;
    assert_eq!(st_forb, StatusCode::FORBIDDEN);

    sqlx::query(
        "INSERT INTO extracurricular_scores \
             (extracurricular_id, enrollment_id, semester_id, grade, description) \
         VALUES ($1, $2, $3, 'A', 'Aktif')",
    )
    .bind(fx.extra_pramuka)
    .bind(fx.enr_zaki)
    .bind(fx.sem_active)
    .execute(&pool)
    .await?;

    let (st_sup, sup_body) =
        get(&fx.ctx.app, "/extracurricular-scores", Some("supervisor")).await?;
    assert_eq!(st_sup, StatusCode::OK);
    let sup_rows = sup_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(sup_rows.len(), 1);
    assert_eq!(sup_rows[0]["id"], fx.extra_pramuka.to_string());
    assert_eq!(sup_rows[0]["memberCount"], 2);
    assert_eq!(sup_rows[0]["scoredCount"], 1);
    assert_eq!(sup_rows[0]["canManage"], true);

    assert_extra_list_other_callers(&fx).await?;
    Ok(())
}

async fn assert_extra_list_other_callers(fx: &ExtraFixture) -> TestResult {
    let (st_read, read_body) = get(&fx.ctx.app, "/extracurricular-scores", Some("reader")).await?;
    assert_eq!(st_read, StatusCode::OK);
    let read_rows = read_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(read_rows.len(), 2);
    assert!(read_rows.iter().all(|r| r["canManage"] == false));

    let (st_adm, adm_body) = get(&fx.ctx.app, "/extracurricular-scores", Some("admin")).await?;
    assert_eq!(st_adm, StatusCode::OK);
    let adm_rows = adm_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(adm_rows.len(), 2);
    assert!(adm_rows.iter().all(|r| r["canManage"] == true));

    let (st_other, other_body) = get(
        &fx.ctx.app,
        &format!("/extracurricular-scores?semesterId={}", fx.sem_other),
        Some("admin"),
    )
    .await?;
    assert_eq!(st_other, StatusCode::OK);
    assert_eq!(other_body["data"].as_array().map(Vec::len), Some(0));

    let (st_missing, _) = get(
        &fx.ctx.app,
        &format!("/extracurricular-scores?semesterId={}", Uuid::new_v4()),
        Some("admin"),
    )
    .await?;
    assert_eq!(st_missing, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn extracurricular_get_members_and_save_scores_atomically(pool: PgPool) -> TestResult {
    let fx = setup_extra_fixture(pool.clone()).await?;
    sqlx::query("INSERT INTO homeroom_records (enrollment_id, extracurriculars) VALUES ($1, $2)")
        .bind(fx.enr_zaki)
        .bind(json!([
            { "name": "Pramuka", "score": 80, "grade": "B" },
            { "name": "Silat", "score": null, "grade": "A" }
        ]))
        .execute(&pool)
        .await?;

    let (st_missing, _) = get(
        &fx.ctx.app,
        &format!("/extracurricular-scores/{}", Uuid::new_v4()),
        Some("reader"),
    )
    .await?;
    assert_eq!(st_missing, StatusCode::NOT_FOUND);

    let (st_get, get_body) = get(
        &fx.ctx.app,
        &format!("/extracurricular-scores/{}", fx.extra_pramuka),
        Some("reader"),
    )
    .await?;
    assert_eq!(st_get, StatusCode::OK);
    let members = get_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(members.len(), 2);
    assert_eq!(members[0]["classroomCode"], "VII-2");
    assert_eq!(members[0]["studentName"], "Ahmad");
    assert_eq!(members[1]["classroomCode"], "VII-10");
    assert_eq!(members[1]["studentName"], "Zaki");

    assert_extra_save_rejections(&fx).await?;
    assert_extra_save(&pool, &fx).await?;
    assert_extra_clear(&pool, &fx).await?;
    Ok(())
}

async fn assert_extra_save_rejections(fx: &ExtraFixture) -> TestResult {
    let url = format!("/extracurricular-scores/{}", fx.extra_pramuka);
    let (st_forb, _) = put(
        &fx.ctx.app,
        &url,
        Some("other-teacher"),
        json!({ "scores": [{ "enrollmentId": fx.enr_zaki, "grade": "A", "description": null }] }),
    )
    .await?;
    assert_eq!(st_forb, StatusCode::FORBIDDEN);

    let (st_non_member, _) = put(
        &fx.ctx.app,
        &url,
        Some("supervisor"),
        json!({ "scores": [{ "enrollmentId": fx.enr_budi, "grade": "A" }] }),
    )
    .await?;
    assert_eq!(st_non_member, StatusCode::BAD_REQUEST);

    let too_long = "x".repeat(501);
    let (st_long, _) = put(
        &fx.ctx.app,
        &url,
        Some("supervisor"),
        json!({ "scores": [{ "enrollmentId": fx.enr_zaki, "grade": "A", "description": too_long }] }),
    )
    .await?;
    assert_eq!(st_long, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn assert_extra_save(pool: &PgPool, fx: &ExtraFixture) -> TestResult {
    let url = format!("/extracurricular-scores/{}", fx.extra_pramuka);
    let (st_save, save_body) = put(
        &fx.ctx.app,
        &url,
        Some("supervisor"),
        json!({
            "scores": [
                { "enrollmentId": fx.enr_zaki, "grade": "A", "description": "  Juara latihan  " },
                { "enrollmentId": fx.enr_ahmad, "grade": "B", "description": "   " }
            ]
        }),
    )
    .await?;
    assert_eq!(st_save, StatusCode::OK);
    let rows = save_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(rows[0]["enrollmentId"], fx.enr_ahmad.to_string());
    assert_eq!(rows[0]["grade"], "B");
    assert!(rows[0]["description"].is_null());
    assert_eq!(rows[1]["enrollmentId"], fx.enr_zaki.to_string());
    assert_eq!(rows[1]["grade"], "A");
    assert_eq!(rows[1]["description"], "Juara latihan");

    let employee_json: Value = sqlx::query_scalar(
        "SELECT extracurriculars FROM homeroom_records WHERE enrollment_id = $1",
    )
    .bind(fx.enr_zaki)
    .fetch_one(pool)
    .await?;
    assert_eq!(
        employee_json,
        json!([
            { "name": "Silat", "score": null, "grade": "A" },
            { "name": "Pramuka", "score": null, "grade": "A", "description": "Juara latihan" }
        ])
    );
    Ok(())
}

async fn assert_extra_clear(pool: &PgPool, fx: &ExtraFixture) -> TestResult {
    let url = format!("/extracurricular-scores/{}", fx.extra_pramuka);
    let (st_clear, clear_body) = put(
        &fx.ctx.app,
        &url,
        Some("admin"),
        json!({
            "scores": [
                { "enrollmentId": fx.enr_zaki, "grade": null, "description": null }
            ]
        }),
    )
    .await?;
    assert_eq!(st_clear, StatusCode::OK);
    let cleared = clear_body["data"].as_array().ok_or("expected array")?;
    assert!(cleared[1]["grade"].is_null());
    assert!(cleared[1]["description"].is_null());

    let employee_after: Value = sqlx::query_scalar(
        "SELECT extracurriculars FROM homeroom_records WHERE enrollment_id = $1",
    )
    .bind(fx.enr_zaki)
    .fetch_one(pool)
    .await?;
    assert_eq!(
        employee_after,
        json!([{ "name": "Silat", "score": null, "grade": "A" }])
    );

    let (st_list, list_body) =
        get(&fx.ctx.app, "/extracurricular-scores", Some("supervisor")).await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(list_body["data"][0]["scoredCount"], 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cocurricular_dimensions_returns_all_13_entries(pool: PgPool) -> TestResult {
    let fx = setup_cocurr_fixture(pool).await?;
    let (st_unauth, _) = get(&fx.ctx.app, "/cocurricular-scores/dimensions", None).await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);
    let (st_forb, _) = get(
        &fx.ctx.app,
        "/cocurricular-scores/dimensions",
        Some("no-perms"),
    )
    .await?;
    assert_eq!(st_forb, StatusCode::FORBIDDEN);

    let (st, body) = get(
        &fx.ctx.app,
        "/cocurricular-scores/dimensions",
        Some("outsider"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let expected = json!([
        { "group": "Panca Cinta", "label": "Cinta Allah dan Rasul-Nya" },
        { "group": "Panca Cinta", "label": "Cinta Ilmu" },
        { "group": "Panca Cinta", "label": "Cinta Lingkungan" },
        { "group": "Panca Cinta", "label": "Cinta Diri dan Sesama" },
        { "group": "Panca Cinta", "label": "Cinta Tanah Air" },
        { "group": "DPL", "label": "Keimanan dan Ketakwaan terhadap Tuhan YME" },
        { "group": "DPL", "label": "Kewargaan" },
        { "group": "DPL", "label": "Penalaran Kritis" },
        { "group": "DPL", "label": "Kreativitas" },
        { "group": "DPL", "label": "Kolaborasi" },
        { "group": "DPL", "label": "Kemandirian" },
        { "group": "DPL", "label": "Kesehatan" },
        { "group": "DPL", "label": "Komunikasi" }
    ]);
    assert_eq!(body["data"], expected);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cocurricular_teachers_require_manage_all_validate_employee_and_replace_atomically(
    pool: PgPool,
) -> TestResult {
    let fx = setup_cocurr_fixture(pool).await?;
    let url = format!("/cocurricular-scores/classrooms/{}/teachers", fx.room_beta);

    let (st_forb_get, _) = get(&fx.ctx.app, &url, Some("teacher1")).await?;
    assert_eq!(st_forb_get, StatusCode::FORBIDDEN);
    let (st_forb_put, _) = put(
        &fx.ctx.app,
        &url,
        Some("teacher1"),
        json!({ "employeeIds": [fx.emp_first] }),
    )
    .await?;
    assert_eq!(st_forb_put, StatusCode::FORBIDDEN);

    let (st_set, set_body) = put(
        &fx.ctx.app,
        &url,
        Some("admin"),
        json!({ "employeeIds": [fx.emp_first, fx.emp_first, fx.emp_second] }),
    )
    .await?;
    assert_eq!(st_set, StatusCode::OK);
    assert_eq!(
        set_body["data"],
        json!([fx.emp_first.to_string(), fx.emp_second.to_string()])
    );

    assert_teacher_validation_and_replace(&fx, &url).await?;
    Ok(())
}

async fn assert_teacher_validation_and_replace(fx: &CocurrFixture, url: &str) -> TestResult {
    let (st_bad_employee, _) = put(
        &fx.ctx.app,
        url,
        Some("admin"),
        json!({ "employeeIds": [fx.emp_first, Uuid::new_v4()] }),
    )
    .await?;
    assert_eq!(st_bad_employee, StatusCode::BAD_REQUEST);

    let (st_get, get_body) = get(&fx.ctx.app, url, Some("admin")).await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(get_body["data"].as_array().map(Vec::len), Some(2));

    let (st_replace, rep_body) = put(
        &fx.ctx.app,
        url,
        Some("admin"),
        json!({ "employeeIds": [fx.emp_second] }),
    )
    .await?;
    assert_eq!(st_replace, StatusCode::OK);
    assert_eq!(rep_body["data"], json!([fx.emp_second.to_string()]));

    let (st_clear, clear_body) = put(
        &fx.ctx.app,
        url,
        Some("admin"),
        json!({ "employeeIds": [] }),
    )
    .await?;
    assert_eq!(st_clear, StatusCode::OK);
    assert_eq!(clear_body["data"], json!([]));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cocurricular_classrooms_and_detail_enforce_access_scope(pool: PgPool) -> TestResult {
    let fx = setup_cocurr_fixture(pool).await?;
    let (st_assign, _) = put(
        &fx.ctx.app,
        &format!("/cocurricular-scores/classrooms/{}/teachers", fx.room_beta),
        Some("admin"),
        json!({ "employeeIds": [fx.emp_first] }),
    )
    .await?;
    assert_eq!(st_assign, StatusCode::OK);

    let (st_adm, adm) = get(
        &fx.ctx.app,
        "/cocurricular-scores/classrooms",
        Some("admin"),
    )
    .await?;
    assert_eq!(st_adm, StatusCode::OK);
    let adm_rows = adm["data"].as_array().ok_or("expected array")?;
    assert_eq!(adm_rows.len(), 2);
    assert_eq!(adm_rows[0]["code"], "VII-2");
    assert_eq!(adm_rows[1]["code"], "VII-10");
    assert!(adm_rows.iter().all(|r| r["canManage"] == true));

    let (st_first, first_res) = get(
        &fx.ctx.app,
        "/cocurricular-scores/classrooms",
        Some("teacher1"),
    )
    .await?;
    assert_eq!(st_first, StatusCode::OK);
    assert_eq!(first_res["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(first_res["data"][0]["id"], fx.room_beta.to_string());
    assert_eq!(first_res["data"][0]["canManage"], true);

    assert_classroom_list_homeroom_and_outsider(&fx).await?;
    assert_detail_access(&fx).await?;
    Ok(())
}

async fn assert_classroom_list_homeroom_and_outsider(fx: &CocurrFixture) -> TestResult {
    let (st_employee, employee_body) = get(
        &fx.ctx.app,
        "/cocurricular-scores/classrooms",
        Some("homeroom"),
    )
    .await?;
    assert_eq!(st_employee, StatusCode::OK);
    assert_eq!(employee_body["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(employee_body["data"][0]["id"], fx.room_alpha.to_string());
    assert_eq!(employee_body["data"][0]["canManage"], false);

    let (st_out, out_body) = get(
        &fx.ctx.app,
        "/cocurricular-scores/classrooms",
        Some("outsider"),
    )
    .await?;
    assert_eq!(st_out, StatusCode::OK);
    assert_eq!(out_body["data"].as_array().map(Vec::len), Some(0));
    Ok(())
}

async fn assert_detail_access(fx: &CocurrFixture) -> TestResult {
    let alpha_url = format!("/cocurricular-scores/classrooms/{}", fx.room_alpha);
    let beta_url = format!("/cocurricular-scores/classrooms/{}", fx.room_beta);

    let (st_beta_ok, beta_body) = get(&fx.ctx.app, &beta_url, Some("teacher1")).await?;
    assert_eq!(st_beta_ok, StatusCode::OK);
    assert_eq!(beta_body["data"]["canManage"], true);
    assert_eq!(beta_body["data"]["students"][0]["studentName"], "Aisyah");
    assert_eq!(beta_body["data"]["students"][1]["studentName"], "Budi");

    let (st_alpha_denied, _) = get(&fx.ctx.app, &alpha_url, Some("teacher1")).await?;
    assert_eq!(st_alpha_denied, StatusCode::FORBIDDEN);

    let (st_employee_ok, alpha_body) = get(&fx.ctx.app, &alpha_url, Some("homeroom")).await?;
    assert_eq!(st_employee_ok, StatusCode::OK);
    assert_eq!(alpha_body["data"]["canManage"], false);

    let (st_employee_denied, _) = get(&fx.ctx.app, &beta_url, Some("homeroom")).await?;
    assert_eq!(st_employee_denied, StatusCode::FORBIDDEN);

    let (st_out_denied, _) = get(&fx.ctx.app, &alpha_url, Some("outsider")).await?;
    assert_eq!(st_out_denied, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cocurricular_activities_crud_validates_and_enforces_creator_or_manage_all(
    pool: PgPool,
) -> TestResult {
    let fx = setup_cocurr_fixture(pool.clone()).await?;
    let (st_assign, _) = put(
        &fx.ctx.app,
        &format!("/cocurricular-scores/classrooms/{}/teachers", fx.room_beta),
        Some("admin"),
        json!({ "employeeIds": [fx.emp_first, fx.emp_second] }),
    )
    .await?;
    assert_eq!(st_assign, StatusCode::OK);

    assert_activity_create_validations(&fx).await?;
    let act_id = create_sample_activity(&fx).await?;
    assert_activity_edit(&fx, &act_id).await?;
    assert_activity_delete(&pool, &fx, &act_id).await?;
    Ok(())
}

async fn assert_activity_create_validations(fx: &CocurrFixture) -> TestResult {
    let url = format!(
        "/cocurricular-scores/classrooms/{}/activities",
        fx.room_beta
    );
    let (st_bad_dim, _) = post(
        &fx.ctx.app,
        &url,
        Some("teacher1"),
        json!({ "dimension": "Dimensi Palsu", "description": "Valid" }),
    )
    .await?;
    assert_eq!(st_bad_dim, StatusCode::BAD_REQUEST);

    let (st_empty, _) = post(
        &fx.ctx.app,
        &url,
        Some("teacher1"),
        json!({ "dimension": "Cinta Ilmu", "description": "   " }),
    )
    .await?;
    assert_eq!(st_empty, StatusCode::BAD_REQUEST);

    let (st_long, _) = post(
        &fx.ctx.app,
        &url,
        Some("teacher1"),
        json!({ "dimension": "Cinta Ilmu", "description": "a".repeat(256) }),
    )
    .await?;
    assert_eq!(st_long, StatusCode::BAD_REQUEST);

    let (st_forb, _) = post(
        &fx.ctx.app,
        &format!(
            "/cocurricular-scores/classrooms/{}/activities",
            fx.room_alpha
        ),
        Some("homeroom"),
        json!({ "dimension": "Cinta Ilmu", "description": "Kerja bakti" }),
    )
    .await?;
    assert_eq!(st_forb, StatusCode::FORBIDDEN);
    Ok(())
}

async fn create_sample_activity(fx: &CocurrFixture) -> Result<String, Box<dyn std::error::Error>> {
    let url = format!(
        "/cocurricular-scores/classrooms/{}/activities",
        fx.room_beta
    );
    let (st, body) = post(
        &fx.ctx.app,
        &url,
        Some("teacher1"),
        json!({ "dimension": "Cinta Lingkungan", "description": "  Menanam pohon  " }),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(
        body["data"]["activities"][0]["dimension"],
        "Cinta Lingkungan"
    );
    assert_eq!(
        body["data"]["activities"][0]["description"],
        "Menanam pohon"
    );
    assert_eq!(body["data"]["activities"][0]["canEdit"], true);
    let id = body["data"]["activities"][0]["id"]
        .as_str()
        .ok_or("missing activity id")?
        .to_owned();
    Ok(id)
}

async fn assert_activity_edit(fx: &CocurrFixture, act_id: &str) -> TestResult {
    let act_url = format!("/cocurricular-scores/activities/{act_id}");
    let (status_view, view_body) = get(
        &fx.ctx.app,
        &format!("/cocurricular-scores/classrooms/{}", fx.room_beta),
        Some("teacher2"),
    )
    .await?;
    assert_eq!(status_view, StatusCode::OK);
    assert_eq!(view_body["data"]["activities"][0]["canEdit"], false);

    let (status_denied, _) = patch(
        &fx.ctx.app,
        &act_url,
        Some("teacher2"),
        json!({ "description": "Diubah orang lain" }),
    )
    .await?;
    assert_eq!(status_denied, StatusCode::FORBIDDEN);

    let (status_updated, updated_body) = patch(
        &fx.ctx.app,
        &act_url,
        Some("teacher1"),
        json!({ "dimension": "Kolaborasi", "description": "  Kerja kelompok  " }),
    )
    .await?;
    assert_eq!(status_updated, StatusCode::OK);
    assert_eq!(
        updated_body["data"]["activities"][0]["dimension"],
        "Kolaborasi"
    );
    assert_eq!(
        updated_body["data"]["activities"][0]["description"],
        "Kerja kelompok"
    );
    Ok(())
}

async fn assert_activity_delete(pool: &PgPool, fx: &CocurrFixture, act_id: &str) -> TestResult {
    let act_url = format!("/cocurricular-scores/activities/{act_id}");
    let (status_forb, _) = del(&fx.ctx.app, &act_url, Some("teacher2")).await?;
    assert_eq!(status_forb, StatusCode::FORBIDDEN);

    let (status_ok, del_body) = del(&fx.ctx.app, &act_url, Some("admin")).await?;
    assert_eq!(status_ok, StatusCode::OK);
    assert_eq!(
        del_body["data"]["activities"].as_array().map(Vec::len),
        Some(0)
    );

    let act_uuid = act_id.parse::<Uuid>()?;
    let is_soft_deleted: bool = sqlx::query_scalar(
        "SELECT deleted_at IS NOT NULL FROM cocurricular_activities WHERE id = $1",
    )
    .bind(act_uuid)
    .fetch_one(pool)
    .await?;
    assert!(is_soft_deleted);

    let (status_gone, _) = patch(
        &fx.ctx.app,
        &act_url,
        Some("admin"),
        json!({ "description": "Lagi" }),
    )
    .await?;
    assert_eq!(status_gone, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cocurricular_activity_scores_upsert_and_clear_atomically(pool: PgPool) -> TestResult {
    let fx = setup_cocurr_fixture(pool.clone()).await?;
    let (st_assign, _) = put(
        &fx.ctx.app,
        &format!("/cocurricular-scores/classrooms/{}/teachers", fx.room_beta),
        Some("admin"),
        json!({ "employeeIds": [fx.emp_first, fx.emp_second] }),
    )
    .await?;
    assert_eq!(st_assign, StatusCode::OK);
    let act_id = create_sample_activity(&fx).await?;
    let scores_url = format!("/cocurricular-scores/activities/{act_id}/scores");

    let (st_forb, _) = put(
        &fx.ctx.app,
        &scores_url,
        Some("homeroom"),
        json!({ "scores": [{ "enrollmentId": fx.enr_budi, "level": "SB" }] }),
    )
    .await?;
    assert_eq!(st_forb, StatusCode::FORBIDDEN);

    let (st_bad_member, _) = put(
        &fx.ctx.app,
        &scores_url,
        Some("teacher2"),
        json!({ "scores": [{ "enrollmentId": fx.enr_siti, "level": "B" }] }),
    )
    .await?;
    assert_eq!(st_bad_member, StatusCode::BAD_REQUEST);

    assert_cocurr_score_upsert_and_clear(&pool, &fx, &act_id, &scores_url).await?;
    Ok(())
}

async fn assert_cocurr_score_upsert_and_clear(
    pool: &PgPool,
    fx: &CocurrFixture,
    act_id: &str,
    scores_url: &str,
) -> TestResult {
    let (st_save, save_body) = put(
        &fx.ctx.app,
        scores_url,
        Some("teacher2"),
        json!({
            "scores": [
                { "enrollmentId": fx.enr_aisyah, "level": "SB" },
                { "enrollmentId": fx.enr_budi, "level": "K" }
            ]
        }),
    )
    .await?;
    assert_eq!(st_save, StatusCode::OK);
    assert_eq!(save_body["data"]["students"][0]["levels"][act_id], "SB");
    assert_eq!(save_body["data"]["students"][1]["levels"][act_id], "K");

    let (st_clear, upd_body) = put(
        &fx.ctx.app,
        scores_url,
        Some("teacher1"),
        json!({
            "scores": [
                { "enrollmentId": fx.enr_aisyah, "level": "C" },
                { "enrollmentId": fx.enr_budi, "level": null }
            ]
        }),
    )
    .await?;
    assert_eq!(st_clear, StatusCode::OK);
    assert_eq!(upd_body["data"]["students"][0]["levels"][act_id], "C");
    assert!(
        upd_body["data"]["students"][1]["levels"]
            .get(act_id)
            .is_none()
    );

    let db_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::BIGINT FROM cocurricular_scores WHERE activity_id = $1",
    )
    .bind(act_id.parse::<Uuid>()?)
    .fetch_one(pool)
    .await?;
    assert_eq!(db_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cocurricular_submit_and_mine_only_work_end_to_end(pool: PgPool) -> TestResult {
    let fx = setup_cocurr_fixture(pool.clone()).await?;
    let (st_assign, _) = put(
        &fx.ctx.app,
        &format!("/cocurricular-scores/classrooms/{}/teachers", fx.room_beta),
        Some("admin"),
        json!({ "employeeIds": [fx.emp_first] }),
    )
    .await?;
    assert_eq!(st_assign, StatusCode::OK);

    let (st_mine_admin, mine_admin) = get(
        &fx.ctx.app,
        "/cocurricular-scores/classrooms?mineOnly=true",
        Some("admin"),
    )
    .await?;
    assert_eq!(st_mine_admin, StatusCode::OK);
    assert_eq!(mine_admin["data"].as_array().map(Vec::len), Some(0));

    let (st_mine_t1, mine_t1) = get(
        &fx.ctx.app,
        "/cocurricular-scores/classrooms?mineOnly=true",
        Some("teacher1"),
    )
    .await?;
    assert_eq!(st_mine_t1, StatusCode::OK);
    assert_eq!(mine_t1["data"].as_array().map(Vec::len), Some(1));

    let (st_create, created) = post(
        &fx.ctx.app,
        &format!(
            "/cocurricular-scores/classrooms/{}/activities",
            fx.room_beta
        ),
        Some("teacher1"),
        json!({ "dimension": "Cinta Ilmu", "description": "Literasi" }),
    )
    .await?;
    assert_eq!(st_create, StatusCode::CREATED);
    let act_id = created["data"]["activities"][0]["id"]
        .as_str()
        .ok_or("act_id")?
        .to_owned();
    assert!(created["data"]["activities"][0]["submittedAt"].is_null());
    assert_eq!(created["data"]["activities"][0]["hasUnsentChanges"], false);

    let (st_save, _) = put(
        &fx.ctx.app,
        &format!("/cocurricular-scores/activities/{act_id}/scores"),
        Some("teacher1"),
        json!({ "scores": [{ "enrollmentId": fx.enr_aisyah, "level": "SB" }] }),
    )
    .await?;
    assert_eq!(st_save, StatusCode::OK);

    let (st_sub_read_only, _) = post(
        &fx.ctx.app,
        &format!("/cocurricular-scores/activities/{act_id}/submit"),
        Some("outsider"),
        json!({}),
    )
    .await?;
    assert_eq!(st_sub_read_only, StatusCode::FORBIDDEN);
    let (st_sub_unassigned, _) = post(
        &fx.ctx.app,
        &format!("/cocurricular-scores/activities/{act_id}/submit"),
        Some("teacher2"),
        json!({}),
    )
    .await?;
    assert_eq!(st_sub_unassigned, StatusCode::FORBIDDEN);
    let (st_sub, sub_body) = post(
        &fx.ctx.app,
        &format!("/cocurricular-scores/activities/{act_id}/submit"),
        Some("teacher1"),
        json!({}),
    )
    .await?;
    assert_eq!(st_sub, StatusCode::OK);
    assert!(!sub_body["data"]["activities"][0]["submittedAt"].is_null());
    assert_eq!(sub_body["data"]["activities"][0]["hasUnsentChanges"], false);

    let (st_edit, edit_body) = put(
        &fx.ctx.app,
        &format!("/cocurricular-scores/activities/{act_id}/scores"),
        Some("teacher1"),
        json!({ "scores": [{ "enrollmentId": fx.enr_aisyah, "level": "B" }] }),
    )
    .await?;
    assert_eq!(st_edit, StatusCode::OK);
    assert_eq!(edit_body["data"]["activities"][0]["hasUnsentChanges"], true);

    let (st_sub_all_read_only, _) = post(
        &fx.ctx.app,
        &format!("/cocurricular-scores/classrooms/{}/submit", fx.room_beta),
        Some("outsider"),
        json!({}),
    )
    .await?;
    assert_eq!(st_sub_all_read_only, StatusCode::FORBIDDEN);
    let (st_sub_all_unassigned, _) = post(
        &fx.ctx.app,
        &format!("/cocurricular-scores/classrooms/{}/submit", fx.room_beta),
        Some("teacher2"),
        json!({}),
    )
    .await?;
    assert_eq!(st_sub_all_unassigned, StatusCode::FORBIDDEN);
    let (st_sub_all, all_body) = post(
        &fx.ctx.app,
        &format!("/cocurricular-scores/classrooms/{}/submit", fx.room_beta),
        Some("teacher1"),
        json!({}),
    )
    .await?;
    assert_eq!(st_sub_all, StatusCode::OK);
    assert_eq!(all_body["data"]["activities"][0]["hasUnsentChanges"], false);
    Ok(())
}
