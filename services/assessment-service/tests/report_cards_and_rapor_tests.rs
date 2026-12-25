mod common;
mod report_cards_and_rapor_tests {
    pub mod helpers;
}

use std::sync::atomic::Ordering;

use assessment_service::platform::academic_lookup::{
    AcademicSettingSummary, ExtracurricularRoster, HomeroomSupervisor, StudentAchievement,
    SubjectNameRef, SubjectPlacementRef,
};
use assessment_service::platform::employee_lookup::EmployeeNumbers;
use assessment_service::platform::student_identity::{
    StudentPersonalDataParty, StudentPersonalDataSummary,
};
use axum::http::{Method, StatusCode};
use common::{MockIdentityPort, PROVISIONING_TOKEN, TestResult, send_json};
use report_cards_and_rapor_tests::helpers::{
    RaporWorld, delete, get, make_address_wire, make_assignment, make_classroom, make_enrollment,
    make_profile, patch, post, put, register_semester, seed_attendance, seed_submission, setup_app,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

fn all_perms() -> &'static [&'static str] {
    &[
        "report-cards.read",
        "report-cards.read-own",
        "report-cards.create",
        "report-cards.update",
        "report-cards.publish",
        "report-cards.delete",
        "homeroom-records.read",
        "homeroom-records.read-all",
    ]
}

struct ClassFixture {
    world: RaporWorld,
    ay_id: Uuid,
    sem_id: Uuid,
    grade_id: Uuid,
    cls_id: Uuid,
    sub_math: Uuid,
    ta_math: Uuid,
    ta_fiqh: Uuid,
    stu_a: Uuid,
    user_a: Uuid,
    enr_a: Uuid,
    enr_b: Uuid,
}

fn seed_world_subjects(
    world: &mut RaporWorld,
    grade_id: Uuid,
    sub_fiqh: Uuid,
    sub_math: Uuid,
    sub_unscored: Uuid,
) {
    world.subjects.insert(
        sub_fiqh,
        SubjectNameRef {
            id: sub_fiqh,
            code: Some("FQH".to_owned()),
            name: "Fikih".to_owned(),
        },
    );
    world.subjects.insert(
        sub_math,
        SubjectNameRef {
            id: sub_math,
            code: Some("MTK".to_owned()),
            name: "Matematika".to_owned(),
        },
    );
    world.subjects.insert(
        sub_unscored,
        SubjectNameRef {
            id: sub_unscored,
            code: Some("IPA".to_owned()),
            name: "IPA".to_owned(),
        },
    );
    world.subject_layouts.insert(
        grade_id,
        vec![
            SubjectPlacementRef {
                subject_id: sub_fiqh,
                parent_label: Some("Pendidikan Agama Islam".to_owned()),
                sort_order: 1,
            },
            SubjectPlacementRef {
                subject_id: sub_math,
                parent_label: None,
                sort_order: 2,
            },
            SubjectPlacementRef {
                subject_id: sub_unscored,
                parent_label: None,
                sort_order: 3,
            },
        ],
    );
}

fn seed_world_students(
    world: &mut RaporWorld,
    cls_id: Uuid,
    sem_id: Uuid,
) -> (Uuid, Uuid, Uuid, Uuid) {
    let stu_a = Uuid::new_v4();
    let stu_b = Uuid::new_v4();
    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    let enr_a = Uuid::new_v4();
    let enr_b = Uuid::new_v4();
    world.enrollments.insert(
        enr_a,
        make_enrollment(enr_a, stu_a, cls_id, sem_id, user_a, "Ahmad", "1001"),
    );
    world.enrollments.insert(
        enr_b,
        make_enrollment(enr_b, stu_b, cls_id, sem_id, user_b, "Budi", "1002"),
    );
    world.student_by_user.insert(user_a, stu_a);
    world.student_by_user.insert(user_b, stu_b);
    world
        .profiles
        .insert(user_a, make_profile(user_a, "Ahmad", "MALE"));
    world
        .profiles
        .insert(user_b, make_profile(user_b, "Budi", "FEMALE"));
    (stu_a, user_a, enr_a, enr_b)
}

fn seed_world_assignments(
    world: &mut RaporWorld,
    cls_id: Uuid,
    sem_id: Uuid,
    grade_and_ay: (Uuid, Uuid),
    sub_fiqh: Uuid,
    sub_math: Uuid,
) -> (Uuid, Uuid) {
    let ta_fiqh = Uuid::new_v4();
    let ta_math = Uuid::new_v4();
    world.teaching_assignments.insert(
        ta_fiqh,
        make_assignment(
            ta_fiqh,
            cls_id,
            sub_fiqh,
            sem_id,
            grade_and_ay,
            "Fikih",
            Some(75),
        ),
    );
    world.teaching_assignments.insert(
        ta_math,
        make_assignment(
            ta_math,
            cls_id,
            sub_math,
            sem_id,
            grade_and_ay,
            "Matematika",
            Some(75),
        ),
    );
    (ta_fiqh, ta_math)
}

fn build_class_fixture(semester_type: &str) -> ClassFixture {
    let mut world = RaporWorld::default();
    let (ay_id, sem_id, grade_id, cls_id) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let (sub_math, sub_fiqh, sub_unscored) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    world.setting = Some(AcademicSettingSummary {
        default_passing_score: Some(75),
        weekly_holidays: vec![5],
        school_name: Some("MTs Persis 241 Al-Ikhlash".to_owned()),
        school_address: Some("Jl. Pesantren No. 1\nBandung".to_owned()),
    });
    register_semester(&mut world, sem_id, ay_id, semester_type, "2026/2027", true);
    world.classrooms.insert(
        cls_id,
        make_classroom(cls_id, "7A", "Kelas 7A", grade_id, 7, "Kelas 7"),
    );
    seed_world_subjects(&mut world, grade_id, sub_fiqh, sub_math, sub_unscored);
    let (ta_fiqh, ta_math) = seed_world_assignments(
        &mut world,
        cls_id,
        sem_id,
        (grade_id, ay_id),
        sub_fiqh,
        sub_math,
    );
    let (stu_a, user_a, enr_a, enr_b) = seed_world_students(&mut world, cls_id, sem_id);
    ClassFixture {
        world,
        ay_id,
        sem_id,
        grade_id,
        cls_id,
        sub_math,
        ta_math,
        ta_fiqh,
        stu_a,
        user_a,
        enr_a,
        enr_b,
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn rapor_settings_defaults_and_validation(pool: PgPool) -> TestResult {
    let identity = MockIdentityPort::new()
        .with_user("admin", Uuid::new_v4(), all_perms())
        .with_user("reader", Uuid::new_v4(), &["report-cards.read"]);
    let ctx = setup_app(pool, RaporWorld::default(), identity, None).await?;

    let (st, body) = get(&ctx.app, "/report-card-formats/settings", Some("reader")).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        body["data"]["conductScale"].as_array().map(Vec::len),
        Some(4)
    );
    assert_eq!(body["data"]["conductScale"][3]["minScore"], 0.0);

    let (st, _) = put(
        &ctx.app,
        "/report-card-formats/settings",
        Some("reader"),
        json!({ "conductScale": [{ "minScore": 0, "letter": "D", "label": "Kurang" }] }),
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    for bad in [
        json!({ "conductScale": [{ "minScore": 10, "letter": "D", "label": "Kurang" }] }),
        json!({ "conductScale": [
            { "minScore": 80, "letter": "B", "label": "Baik" },
            { "minScore": 80, "letter": "C", "label": "Cukup" },
            { "minScore": 0, "letter": "D", "label": "Kurang" }
        ]}),
        json!({ "printDate": "2026-02-30", "conductScale": [{ "minScore": 0, "letter": "D", "label": "Kurang" }] }),
    ] {
        let (st, _) = put(
            &ctx.app,
            "/report-card-formats/settings",
            Some("admin"),
            bad,
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let valid = json!({
        "printPlace": "  Bandung  ",
        "printDate": "2026-12-20",
        "conductScale": [
            { "minScore": 85, "letter": "A", "label": "Sangat Baik" },
            { "minScore": 0, "letter": "B", "label": "Baik" }
        ]
    });
    let (st, saved) = put(
        &ctx.app,
        "/report-card-formats/settings",
        Some("admin"),
        valid,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(saved["data"]["printPlace"], "Bandung");
    let (st, fetched) = get(&ctx.app, "/report-card-formats/settings", Some("reader")).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(fetched["data"]["printDate"], "2026-12-20");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn rapor_data_access_control_and_single_enrollment_not_found(pool: PgPool) -> TestResult {
    let mut fx = build_class_fixture("Genap");
    let (home_u, home_e, out_u, out_e) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    fx.world.employee_by_user.insert(home_u, home_e);
    fx.world.employee_by_user.insert(out_u, out_e);
    fx.world
        .supervises
        .insert((home_e, fx.cls_id, fx.sem_id), true);

    let identity = MockIdentityPort::new()
        .with_user("homeroom", home_u, &["homeroom-records.read"])
        .with_user("outsider", out_u, &["homeroom-records.read"])
        .with_user(
            "admin",
            Uuid::new_v4(),
            &["homeroom-records.read", "homeroom-records.read-all"],
        );
    let ctx = setup_app(pool, fx.world, identity, None).await?;

    let cls_uri = format!(
        "/report-card-formats/classrooms/{}/data?semesterId={}",
        fx.cls_id, fx.sem_id
    );
    assert_eq!(
        get(&ctx.app, &cls_uri, Some("outsider")).await?.0,
        StatusCode::FORBIDDEN
    );
    let (st, body) = get(&ctx.app, &cls_uri, Some("homeroom")).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["students"].as_array().map(Vec::len), Some(2));

    let one_uri = format!(
        "/report-card-formats/classrooms/{}/enrollments/{}/data?semesterId={}",
        fx.cls_id, fx.enr_a, fx.sem_id
    );
    let (st, one) = get(&ctx.app, &one_uri, Some("admin")).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(one["data"]["students"].as_array().map(Vec::len), Some(1));

    let bad_uri = format!(
        "/report-card-formats/classrooms/{}/enrollments/{}/data?semesterId={}",
        fx.cls_id,
        Uuid::new_v4(),
        fx.sem_id
    );
    assert_eq!(
        get(&ctx.app, &bad_uri, Some("admin")).await?.0,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

fn attach_signers(fx: &mut ClassFixture) {
    let (principal_u, homeroom_u) = (Uuid::new_v4(), Uuid::new_v4());
    fx.world
        .role_users
        .insert("HEADMASTER".to_owned(), vec![principal_u]);
    fx.world.profiles.insert(
        principal_u,
        make_profile(principal_u, "Ust. Kepala", "MALE"),
    );
    fx.world.employee_numbers.insert(
        principal_u,
        EmployeeNumbers {
            nip: Some("19800101".to_owned()),
            nuptk: None,
        },
    );
    fx.world.homeroom_supervisors.insert(
        (fx.cls_id, fx.sem_id),
        HomeroomSupervisor {
            employee_id: Uuid::new_v4(),
            user_id: homeroom_u,
        },
    );
    fx.world
        .profiles
        .insert(homeroom_u, make_profile(homeroom_u, "Ust. Wali", "MALE"));
    fx.world.employee_numbers.insert(
        homeroom_u,
        EmployeeNumbers {
            nip: None,
            nuptk: Some("99887766".to_owned()),
        },
    );
}

fn attach_signers_and_rosters(fx: &mut ClassFixture) -> Uuid {
    attach_signers(fx);
    let extra_id = Uuid::new_v4();
    fx.world.extracurricular_rosters.insert(
        fx.sem_id,
        vec![ExtracurricularRoster {
            id: extra_id,
            name: "Pramuka".to_owned(),
            supervisor_employee_id: None,
            enrollment_ids: vec![fx.enr_a],
        }],
    );
    fx.world.achievements.insert(
        fx.sem_id,
        vec![StudentAchievement {
            enrollment_id: fx.enr_a,
            name: "Olimpiade Sains".to_owned(),
            field_name: Some("IPA".to_owned()),
            level_name: Some("Provinsi".to_owned()),
            rank: Some("Juara 1".to_owned()),
        }],
    );
    extra_id
}

async fn seed_cocurricular_and_attendance(pool: &PgPool, fx: &ClassFixture) -> TestResult {
    let act_id = Uuid::new_v4();
    let creator_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO cocurricular_activities \
         (id, classroom_id, semester_id, dimension, description, created_by_user_id, \
          submitted_at, submitted_by_id, submitted_scores) \
         VALUES ($1, $2, $3, 'Cinta Ilmu', 'Projek literasi', $4, \
                 NOW(), $4, jsonb_build_object($5::text, 'SB'))",
    )
    .bind(act_id)
    .bind(fx.cls_id)
    .bind(fx.sem_id)
    .bind(creator_id)
    .bind(fx.enr_a)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO cocurricular_scores (activity_id, enrollment_id, level) VALUES ($1, $2, 'SB')",
    )
    .bind(act_id)
    .bind(fx.enr_a)
    .execute(pool)
    .await?;
    let date = jiff::civil::date(2026, 8, 1);
    seed_attendance(pool, fx.enr_a, date, "SICK").await?;
    Ok(())
}

async fn seed_rapor_db_records(pool: &PgPool, fx: &ClassFixture, extra_id: Uuid) -> TestResult {
    seed_submission(
        pool,
        fx.ta_fiqh,
        &[
            (fx.enr_a, 90.0, Some("Thaharah")),
            (fx.enr_b, 80.0, Some("Thaharah")),
        ],
    )
    .await?;
    seed_submission(
        pool,
        fx.ta_math,
        &[(fx.enr_a, 84.0, Some("Aljabar")), (fx.enr_b, 76.0, None)],
    )
    .await?;
    sqlx::query(
        "INSERT INTO homeroom_records \
         (enrollment_id, extracurriculars, worship_conduct, moral_conduct, diligence, \
          homeroom_note, cocurricular_note, promotion_status, promotion_target) \
         VALUES ($1, $2::jsonb, 'A', 'B', 'A', 'Terus semangat', 'Aktif projek', 'PROMOTED', 'VIII')",
    )
    .bind(fx.enr_a)
    .bind(json!([{ "name": "Stale Extra", "score": 50, "grade": "D", "description": "stale" }]))
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO extracurricular_scores \
         (extracurricular_id, enrollment_id, semester_id, grade, description) \
         VALUES ($1, $2, $3, 'A', 'Sangat aktif baris berbaris')",
    )
    .bind(extra_id)
    .bind(fx.enr_a)
    .bind(fx.sem_id)
    .execute(pool)
    .await?;
    seed_cocurricular_and_attendance(pool, fx).await
}

#[sqlx::test(migrations = "./migrations")]
async fn rapor_data_parts_sampul_nilai_rapor_reconciliation_and_signers(
    pool: PgPool,
) -> TestResult {
    let mut fx = build_class_fixture("EVEN");
    let extra_id = attach_signers_and_rosters(&mut fx);
    seed_rapor_db_records(&pool, &fx, extra_id).await?;
    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool, fx.world, identity, Some("HEADMASTER")).await?;

    let (st, sampul) = get(
        &ctx.app,
        &format!(
            "/report-card-formats/classrooms/{}/data?semesterId={}&part=sampul",
            fx.cls_id, fx.sem_id
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(sampul["data"]["signers"]["principal"]["numberLabel"], "NIP");
    assert_eq!(sampul["data"]["signers"]["homeroom"]["numberLabel"], "NIP");
    assert!(sampul["data"]["signers"]["homeroom"]["number"].is_null());

    let (st, nilai) = get(
        &ctx.app,
        &format!(
            "/report-card-formats/classrooms/{}/enrollments/{}/data?semesterId={}&part=nilai",
            fx.cls_id, fx.enr_a, fx.sem_id
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let ahmad = &nilai["data"]["students"][0];
    assert_eq!(ahmad["subjects"][0]["subject"]["words"], "sembilan puluh");
    assert_eq!(ahmad["subjects"][0]["subject"]["classAverage"], 85.0);
    assert_eq!(ahmad["unscoredSubjects"][0]["name"], "IPA");

    let (st, rapor) = get(
        &ctx.app,
        &format!(
            "/report-card-formats/classrooms/{}/enrollments/{}/data?semesterId={}&part=rapor",
            fx.cls_id, fx.enr_a, fx.sem_id
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let stu = &rapor["data"]["students"][0];
    assert_eq!(stu["extracurriculars"][0]["name"], "Pramuka");
    assert_eq!(stu["extracurriculars"][0]["predicate"], "A");
    assert_eq!(stu["personality"][0]["aspect"], "Ibadah");
    assert_eq!(stu["cocurriculars"][0]["predicate"], "sangat baik");
    assert_eq!(stu["achievements"][0]["name"], "Olimpiade Sains");
    assert_eq!(stu["absence"]["sickDays"], 1);
    assert_eq!(stu["promotion"], "Naik ke kelas VIII");
    Ok(())
}

fn seed_identitas_crowd(fx: &mut ClassFixture) {
    let party = |name: &str, occupation: Option<&str>| {
        Some(StudentPersonalDataParty {
            name: name.to_owned(),
            occupation: occupation.map(str::to_owned),
        })
    };
    fx.world.biodata.insert(
        fx.stu_a,
        StudentPersonalDataSummary {
            id: fx.stu_a,
            user_id: fx.user_a,
            child_order: Some(2),
            family_status: Some("Anak Kandung".to_owned()),
            previous_school_name: Some("SDN 1 Cibiru".to_owned()),
            admitted_at: Some(jiff::civil::date(2025, 7, 14)),
            admitted_grade_name: Some("Kelas 7".to_owned()),
            father: party("Bapak Ahmad", Some("Guru")),
            mother: party("Ibu Ahmad", None),
            guardian: party("Paman Ahmad", Some("Wiraswasta")),
            parent_contacts: Vec::new(),
        },
    );
    fx.world
        .addresses
        .insert(fx.user_a, make_address_wire(fx.user_a, "Jl. Mawar 10"));
    for idx in 0..203_usize {
        let (eid, sid, uid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        fx.world.enrollments.insert(
            eid,
            make_enrollment(
                eid,
                sid,
                fx.cls_id,
                fx.sem_id,
                uid,
                &format!("Santri {idx:03}"),
                &format!("2{idx:03}"),
            ),
        );
        fx.world
            .profiles
            .insert(uid, make_profile(uid, &format!("Santri {idx:03}"), "MALE"));
        fx.world
            .addresses
            .insert(uid, make_address_wire(uid, "Jl. Pesantren"));
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn rapor_data_identitas_biodata_and_chunk_200_addresses(pool: PgPool) -> TestResult {
    let mut fx = build_class_fixture("Ganjil");
    seed_identitas_crowd(&mut fx);
    let calls = fx.world.address_batch_calls.clone();
    let max_batch = fx.world.max_address_batch_size.clone();
    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool, fx.world, identity, None).await?;

    let (st, body) = get(
        &ctx.app,
        &format!(
            "/report-card-formats/classrooms/{}/data?semesterId={}&part=identitas",
            fx.cls_id, fx.sem_id
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert!(calls.load(Ordering::SeqCst) >= 2);
    assert!(max_batch.load(Ordering::SeqCst) <= 200);
    let ahmad = body["data"]["students"]
        .as_array()
        .and_then(|arr| {
            arr.iter()
                .find(|r| r["enrollmentId"] == fx.enr_a.to_string())
        })
        .cloned()
        .unwrap_or(Value::Null);
    assert_eq!(ahmad["biodata"]["gender"], "Laki-laki");
    assert_eq!(ahmad["biodata"]["fatherName"], "Bapak Ahmad");
    assert_eq!(ahmad["biodata"]["admittedAt"], "2025-07-14");
    assert_eq!(
        ahmad["biodata"]["guardianAddress"],
        ahmad["biodata"]["address"]
    );
    Ok(())
}

async fn seed_one_history_semester(
    pool: &PgPool,
    fx: &mut ClassFixture,
    past_cls: Uuid,
    sem_type: &str,
    score: f64,
    is_published: bool,
) -> TestResult {
    let (past_sem, past_enr, past_ta) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    register_semester(
        &mut fx.world,
        past_sem,
        fx.ay_id,
        sem_type,
        "2026/2027",
        false,
    );
    fx.world.enrollments.insert(
        past_enr,
        make_enrollment(
            past_enr, fx.stu_a, past_cls, past_sem, fx.user_a, "Ahmad", "1001",
        ),
    );
    fx.world.teaching_assignments.insert(
        past_ta,
        make_assignment(
            past_ta,
            past_cls,
            fx.sub_math,
            past_sem,
            (fx.grade_id, fx.ay_id),
            "Matematika",
            Some(75),
        ),
    );
    seed_submission(pool, past_ta, &[(past_enr, score, None)]).await?;
    sqlx::query(
        "INSERT INTO report_cards (enrollment_id, total_average, is_published) \
         VALUES ($1, $2, $3)",
    )
    .bind(past_enr)
    .bind(score)
    .bind(is_published)
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_rekap_history(pool: &PgPool, fx: &mut ClassFixture) -> TestResult {
    let past_cls = Uuid::new_v4();
    fx.world.classrooms.insert(
        past_cls,
        make_classroom(past_cls, "7A-old", "Kelas 7A", fx.grade_id, 7, "Kelas 7"),
    );
    seed_one_history_semester(pool, fx, past_cls, "Ganjil", 88.0, true).await?;
    seed_one_history_semester(pool, fx, past_cls, "EVEN", 60.0, false).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn rapor_data_part_rekap_only_includes_published_semesters(pool: PgPool) -> TestResult {
    let mut fx = build_class_fixture("EVEN");
    seed_rekap_history(&pool, &mut fx).await?;
    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool, fx.world, identity, None).await?;

    let (st, body) = get(
        &ctx.app,
        &format!(
            "/report-card-formats/classrooms/{}/enrollments/{}/data?semesterId={}&part=rekap",
            fx.cls_id, fx.enr_a, fx.sem_id
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let rekap = &body["data"]["students"][0]["rekap"][fx.sub_math.to_string()];
    assert_eq!(rekap["7-ganjil"], 88.0);
    assert_eq!(rekap["7-genap"], Value::Null);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_averages_auth_schema_and_soft_delete_filter(pool: PgPool) -> TestResult {
    let (enr_1, enr_2, enr_del, enr_miss) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    sqlx::query(
        "INSERT INTO report_cards (enrollment_id, total_average) VALUES ($1, 86.5), ($2, NULL)",
    )
    .bind(enr_1)
    .bind(enr_2)
    .execute(&pool)
    .await?;
    sqlx::query("INSERT INTO report_cards (enrollment_id, total_average, deleted_at) VALUES ($1, 91.0, NOW())")
        .bind(enr_del).execute(&pool).await?;

    let ctx = setup_app(pool, RaporWorld::default(), MockIdentityPort::new(), None).await?;
    let (st, _) = send_json(
        &ctx.app,
        Method::POST,
        "/report-cards/averages",
        None,
        Some("bad"),
        Some(json!({ "enrollmentIds": [enr_1] })),
    )
    .await?;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    let (st, body) = send_json(
        &ctx.app,
        Method::POST,
        "/report-cards/averages",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "enrollmentIds": [enr_1, enr_2, enr_del, enr_miss] })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let rows = body["data"].as_array().cloned().unwrap_or_default();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows.iter()
            .find(|r| r["enrollmentId"] == enr_1.to_string())
            .and_then(|r| r["totalAverage"].as_f64()),
        Some(86.5)
    );
    assert_eq!(
        rows.iter()
            .find(|r| r["enrollmentId"] == enr_2.to_string())
            .map(|r| &r["totalAverage"]),
        Some(&Value::Null)
    );
    Ok(())
}

async fn seed_crud_scores_and_attendance(pool: &PgPool, fx: &ClassFixture) -> TestResult {
    seed_submission(
        pool,
        fx.ta_fiqh,
        &[(fx.enr_a, 90.0, None), (fx.enr_b, 80.0, None)],
    )
    .await?;
    seed_submission(
        pool,
        fx.ta_math,
        &[(fx.enr_a, 80.0, None), (fx.enr_b, 70.0, None)],
    )
    .await?;
    for (day, status) in [(2, "SICK"), (3, "EXCUSED"), (4, "ABSENT")] {
        seed_attendance(pool, fx.enr_a, jiff::civil::date(2026, 8, day), status).await?;
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn report_cards_crud_and_detail_without_export(pool: PgPool) -> TestResult {
    let fx = build_class_fixture("Ganjil");
    seed_crud_scores_and_attendance(&pool, &fx).await?;
    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool, fx.world, identity, None).await?;

    let (st, gen_a) = post(
        &ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": fx.enr_a, "employeeNote": "Bagus" }),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let id_a = gen_a["data"]["id"].as_str().unwrap_or_default().to_owned();
    assert_eq!(gen_a["data"]["totalAverage"], 85.0);
    assert_eq!(gen_a["data"]["rank"], 1);

    assert_eq!(
        get(
            &ctx.app,
            &format!("/student-report-cards/{id_a}/export"),
            Some("admin")
        )
        .await?
        .0,
        StatusCode::NOT_FOUND
    );
    let (st, detail) = get(
        &ctx.app,
        &format!("/student-report-cards/{id_a}/detail"),
        Some("admin"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        detail["data"]["attendance"],
        json!({ "SICK": 1, "EXCUSED": 1, "ABSENT": 1 })
    );

    let (st, list) = get(
        &ctx.app,
        &format!(
            "/student-report-cards?classroomIds={}&semesterId={}",
            fx.cls_id, fx.sem_id
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list["meta"]["summary"]["draft"], 1);

    let (st, upd) = patch(
        &ctx.app,
        &format!("/student-report-cards/{id_a}"),
        Some("admin"),
        Some(json!({ "employeeNote": "Diperbarui" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(upd["data"]["employeeNote"], "Diperbarui");

    assert_eq!(
        delete(
            &ctx.app,
            &format!("/student-report-cards/{id_a}"),
            Some("admin")
        )
        .await?
        .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        get(
            &ctx.app,
            &format!("/student-report-cards/{id_a}"),
            Some("admin")
        )
        .await?
        .0,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn report_cards_me_isolation_and_published_conflict(pool: PgPool) -> TestResult {
    let fx = build_class_fixture("Ganjil");
    seed_crud_scores_and_attendance(&pool, &fx).await?;
    let identity = MockIdentityPort::new()
        .with_user("admin", Uuid::new_v4(), all_perms())
        .with_user("student-a", fx.user_a, &["report-cards.read-own"]);
    let ctx = setup_app(pool, fx.world, identity, None).await?;

    let (_, gen_a) = post(
        &ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": fx.enr_a }),
    )
    .await?;
    let id_a = gen_a["data"]["id"].as_str().unwrap_or_default().to_owned();

    let (st, my_before) = get(
        &ctx.app,
        "/student-report-cards/me?isPublished=false",
        Some("student-a"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(my_before["data"].as_array().map(Vec::len), Some(0));
    assert_eq!(
        get(
            &ctx.app,
            &format!("/student-report-cards/me/{id_a}/detail"),
            Some("student-a")
        )
        .await?
        .0,
        StatusCode::NOT_FOUND
    );

    assert_eq!(
        patch(
            &ctx.app,
            &format!("/student-report-cards/{id_a}/publish"),
            Some("admin"),
            None
        )
        .await?
        .0,
        StatusCode::OK
    );
    assert_eq!(
        patch(
            &ctx.app,
            &format!("/student-report-cards/{id_a}"),
            Some("admin"),
            Some(json!({ "employeeNote": "No" }))
        )
        .await?
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        post(
            &ctx.app,
            "/student-report-cards/generate",
            Some("admin"),
            json!({ "enrollmentId": fx.enr_a })
        )
        .await?
        .0,
        StatusCode::CONFLICT
    );

    let (st, my_after) = get(&ctx.app, "/student-report-cards/me", Some("student-a")).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(my_after["meta"]["summary"]["published"], 1);
    let (st, my_det) = get(
        &ctx.app,
        &format!("/student-report-cards/me/{id_a}/detail"),
        Some("student-a"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(my_det["data"]["attendance"]["SICK"], 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn published_rank_and_snapshot_stay_immutable_when_drafts_recalculate(
    pool: PgPool,
) -> TestResult {
    let mut fx = build_class_fixture("Ganjil");
    let (enr_c, stu_c, user_c) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    fx.world.enrollments.insert(
        enr_c,
        make_enrollment(enr_c, stu_c, fx.cls_id, fx.sem_id, user_c, "Citra", "1003"),
    );
    fx.world
        .profiles
        .insert(user_c, make_profile(user_c, "Citra", "FEMALE"));
    seed_submission(
        &pool,
        fx.ta_math,
        &[(fx.enr_a, 90.0, None), (fx.enr_b, 80.0, None)],
    )
    .await?;

    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool.clone(), fx.world, identity, None).await?;

    let (_, gen_a) = post(
        &ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": fx.enr_a }),
    )
    .await?;
    let id_a = gen_a["data"]["id"].as_str().unwrap_or_default().to_owned();
    assert_eq!(
        post(
            &ctx.app,
            "/student-report-cards/generate",
            Some("admin"),
            json!({ "enrollmentId": fx.enr_b })
        )
        .await?
        .0,
        StatusCode::CREATED
    );
    assert_eq!(
        patch(
            &ctx.app,
            &format!("/student-report-cards/{id_a}/publish"),
            Some("admin"),
            None
        )
        .await?
        .0,
        StatusCode::OK
    );

    let snap_before: Option<Value> =
        sqlx::query_scalar("SELECT rapor_snapshot FROM report_cards WHERE enrollment_id = $1")
            .bind(fx.enr_a)
            .fetch_one(&pool)
            .await?;
    assert!(snap_before.is_some());

    seed_submission(
        &pool,
        fx.ta_math,
        &[
            (fx.enr_a, 90.0, None),
            (fx.enr_b, 80.0, None),
            (enr_c, 95.0, None),
        ],
    )
    .await?;
    let (st, bulk) = post(
        &ctx.app,
        "/student-report-cards/generate/bulk",
        Some("admin"),
        json!({ "classroomId": fx.cls_id, "semesterId": fx.sem_id }),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(bulk["data"]["skipped"], 1);
    assert_eq!(bulk["data"]["generated"], 2);

    let (rank_a, snap_after): (Option<i32>, Option<Value>) =
        sqlx::query_as("SELECT rank, rapor_snapshot FROM report_cards WHERE enrollment_id = $1")
            .bind(fx.enr_a)
            .fetch_one(&pool)
            .await?;
    let rank_b: Option<i32> =
        sqlx::query_scalar("SELECT rank FROM report_cards WHERE enrollment_id = $1")
            .bind(fx.enr_b)
            .fetch_one(&pool)
            .await?;
    let rank_c: Option<i32> =
        sqlx::query_scalar("SELECT rank FROM report_cards WHERE enrollment_id = $1")
            .bind(enr_c)
            .fetch_one(&pool)
            .await?;
    assert_eq!(rank_a, Some(1));
    assert_eq!(snap_after, snap_before);
    assert_eq!(rank_c, Some(1));
    assert_eq!(rank_b, Some(3));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn publish_unpublish_lifecycle_snapshots_and_safe_audit(pool: PgPool) -> TestResult {
    let fx = build_class_fixture("Ganjil");
    seed_submission(&pool, fx.ta_math, &[(fx.enr_a, 92.0, Some("Aljabar"))]).await?;
    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool.clone(), fx.world, identity, None).await?;

    let (_, gen_b) = post(
        &ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": fx.enr_b }),
    )
    .await?;
    let id_b = gen_b["data"]["id"].as_str().unwrap_or_default().to_owned();
    assert_eq!(
        patch(
            &ctx.app,
            &format!("/student-report-cards/{id_b}/publish"),
            Some("admin"),
            None
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );

    let (_, gen_a) = post(
        &ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": fx.enr_a }),
    )
    .await?;
    let id_a = gen_a["data"]["id"].as_str().unwrap_or_default().to_owned();
    assert_eq!(
        patch(
            &ctx.app,
            &format!("/student-report-cards/{id_a}/publish"),
            Some("admin"),
            None
        )
        .await?
        .0,
        StatusCode::OK
    );

    let (_, printed) = get(
        &ctx.app,
        &format!(
            "/report-card-formats/classrooms/{}/enrollments/{}/data?semesterId={}&part=rapor",
            fx.cls_id, fx.enr_a, fx.sem_id
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(printed["data"]["students"][0]["isDraft"], false);

    assert_eq!(
        patch(
            &ctx.app,
            &format!("/student-report-cards/{id_a}/publish"),
            Some("admin"),
            None
        )
        .await?
        .0,
        StatusCode::OK
    );
    let snap: Option<Value> =
        sqlx::query_scalar("SELECT rapor_snapshot FROM report_cards WHERE id = $1")
            .bind(Uuid::parse_str(&id_a)?)
            .fetch_one(&pool)
            .await?;
    assert!(snap.is_none());

    let (st, bp) = post(
        &ctx.app,
        "/student-report-cards/publish/bulk",
        Some("admin"),
        json!({ "classroomId": fx.cls_id, "semesterId": fx.sem_id }),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(bp["data"]["published"], 1);
    assert_eq!(bp["data"]["withoutScores"], 1);

    let (st, bu) = post(
        &ctx.app,
        "/student-report-cards/unpublish/bulk",
        Some("admin"),
        json!({ "classroomId": fx.cls_id, "semesterId": fx.sem_id }),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(bu["data"]["unpublished"], 1);

    let actions: Vec<String> = ctx
        .audit
        .entries()
        .await
        .into_iter()
        .map(|e| e.action)
        .filter(|action| action.starts_with("REPORT_CARD"))
        .collect();
    assert_eq!(
        actions,
        vec![
            "REPORT_CARD_PUBLISHED",
            "REPORT_CARD_UNPUBLISHED",
            "REPORT_CARDS_BULK_PUBLISHED",
            "REPORT_CARDS_BULK_UNPUBLISHED"
        ]
    );

    ctx.audit.set_fail_503(true);
    let (st, res) = patch(
        &ctx.app,
        &format!("/student-report-cards/{id_a}/publish"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(res["data"]["isPublished"], true);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn frozen_snapshot_keeps_scores_while_identitas_merges_live_biodata(
    pool: PgPool,
) -> TestResult {
    let mut fx = build_class_fixture("Ganjil");
    fx.world
        .addresses
        .insert(fx.user_a, make_address_wire(fx.user_a, "Jl. Lama 1"));
    seed_submission(&pool, fx.ta_math, &[(fx.enr_a, 90.0, Some("Aljabar"))]).await?;
    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool.clone(), fx.world, identity, None).await?;

    let (_, generated) = post(
        &ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": fx.enr_a, "skipRanking": true }),
    )
    .await?;
    assert_eq!(generated["data"]["rank"], Value::Null);
    let card_id = generated["data"]["id"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert_eq!(
        patch(
            &ctx.app,
            &format!("/student-report-cards/{card_id}/publish"),
            Some("admin"),
            None
        )
        .await?
        .0,
        StatusCode::OK
    );

    seed_submission(&pool, fx.ta_math, &[(fx.enr_a, 50.0, Some("Changed"))]).await?;
    {
        let mut guard = ctx.world.write().await;
        guard
            .addresses
            .insert(fx.user_a, make_address_wire(fx.user_a, "Jl. Baru 99"));
    }

    let (st, printed) = get(
        &ctx.app,
        &format!(
            "/report-card-formats/classrooms/{}/enrollments/{}/data?semesterId={}&part=identitas",
            fx.cls_id, fx.enr_a, fx.sem_id
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let stu = &printed["data"]["students"][0];
    assert_eq!(stu["isDraft"], false);
    assert_eq!(stu["average"], 90.0);
    assert!(
        stu["biodata"]["address"]
            .as_str()
            .is_some_and(|addr| addr.contains("Jl. Baru 99"))
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn list_report_cards_with_classroom_ids_only_and_no_active_semester(
    pool: PgPool,
) -> TestResult {
    let mut fx = build_class_fixture("Ganjil");
    fx.world.active_semester = None;
    let (cls_other, enr_other) = (Uuid::new_v4(), Uuid::new_v4());
    fx.world.classrooms.insert(
        cls_other,
        make_classroom(cls_other, "7B", "Kelas 7B", fx.grade_id, 7, "Kelas 7"),
    );
    fx.world.enrollments.insert(
        enr_other,
        make_enrollment(
            enr_other,
            Uuid::new_v4(),
            cls_other,
            fx.sem_id,
            Uuid::new_v4(),
            "Dina",
            "1004",
        ),
    );
    sqlx::query(
        "INSERT INTO report_cards (enrollment_id, total_average) VALUES ($1, 88.0), ($2, 77.0)",
    )
    .bind(fx.enr_a)
    .bind(enr_other)
    .execute(&pool)
    .await?;

    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool, fx.world, identity, None).await?;

    let (st, body) = get(
        &ctx.app,
        &format!("/student-report-cards?classroomIds={}", fx.cls_id),
        Some("admin"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["meta"]["total"], 1);
    assert_eq!(body["data"][0]["enrollmentId"], fx.enr_a.to_string());
    Ok(())
}

fn seed_extra_fanout_students(
    fx: &mut ClassFixture,
    count: usize,
) -> Vec<(Uuid, f64, Option<&'static str>)> {
    let mut scores = vec![(fx.enr_a, 90.0, None), (fx.enr_b, 85.0, None)];
    for idx in 0..count {
        let (eid, sid, uid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        fx.world.enrollments.insert(
            eid,
            make_enrollment(
                eid,
                sid,
                fx.cls_id,
                fx.sem_id,
                uid,
                &format!("Santri {idx}"),
                &format!("300{idx}"),
            ),
        );
        fx.world
            .profiles
            .insert(uid, make_profile(uid, &format!("Santri {idx}"), "MALE"));
        scores.push((eid, 80.0, None));
    }
    scores
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_generate_and_publish_avoid_per_student_upstream_fanout(pool: PgPool) -> TestResult {
    let mut fx = build_class_fixture("Ganjil");
    let scores = seed_extra_fanout_students(&mut fx, 3);
    seed_submission(&pool, fx.ta_math, &scores).await?;

    let summary_calls = fx.world.enrollment_summary_calls.clone();
    let by_ids_calls = fx.world.enrollment_by_ids_calls.clone();
    let by_cls_calls = fx.world.enrollment_by_classroom_calls.clone();
    let profile_calls = fx.world.profile_batch_calls.clone();
    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool, fx.world, identity, None).await?;

    let (st, gen_res) = post(
        &ctx.app,
        "/student-report-cards/generate/bulk",
        Some("admin"),
        json!({ "classroomId": fx.cls_id, "semesterId": fx.sem_id }),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(gen_res["data"]["generated"], 5);
    assert_eq!(summary_calls.load(Ordering::SeqCst), 0);
    assert_eq!(by_ids_calls.load(Ordering::SeqCst), 0);
    assert_eq!(profile_calls.load(Ordering::SeqCst), 0);
    assert_eq!(by_cls_calls.load(Ordering::SeqCst), 1);

    by_cls_calls.store(0, Ordering::SeqCst);
    let (st, pub_res) = post(
        &ctx.app,
        "/student-report-cards/publish/bulk",
        Some("admin"),
        json!({ "classroomId": fx.cls_id, "semesterId": fx.sem_id }),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(pub_res["data"]["published"], 5);
    assert_eq!(summary_calls.load(Ordering::SeqCst), 0);
    assert_eq!(by_ids_calls.load(Ordering::SeqCst), 0);
    assert_eq!(by_cls_calls.load(Ordering::SeqCst), 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn single_publish_fetches_rekap_only_for_published_student_while_preserving_class_average_and_rank(
    pool: PgPool,
) -> TestResult {
    let mut fx = build_class_fixture("Genap");
    seed_rekap_history(&pool, &mut fx).await?;
    let scores = seed_extra_fanout_students(&mut fx, 3);
    seed_submission(&pool, fx.ta_math, &scores).await?;

    let search_calls = fx.world.enrollment_search_calls.clone();
    let searched = fx.world.enrollment_search_student_ids.clone();
    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool.clone(), fx.world, identity, None).await?;
    let (_, gen_a) = post(
        &ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": fx.enr_a }),
    )
    .await?;
    let id_a = gen_a["data"]["id"].as_str().ok_or("missing id_a")?;

    search_calls.store(0, Ordering::SeqCst);
    if let Ok(mut guard) = searched.lock() {
        guard.clear();
    }
    let (st, pub_res) = patch(
        &ctx.app,
        &format!("/student-report-cards/{id_a}/publish"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(
        (st, pub_res["data"]["isPublished"].as_bool()),
        (StatusCode::OK, Some(true))
    );
    let queried: Vec<Uuid> = searched.lock().map_or_default(|g| g.clone());
    assert_eq!(queried, vec![fx.stu_a]);
    assert_eq!(search_calls.load(Ordering::SeqCst), 2);

    let snap: Value = sqlx::query_scalar::<_, Option<Value>>(
        "SELECT rapor_snapshot FROM report_cards WHERE enrollment_id = $1",
    )
    .bind(fx.enr_a)
    .fetch_one(&pool)
    .await?
    .ok_or("missing frozen rapor snapshot")?;
    assert_eq!(
        (snap["classSize"].as_i64(), snap["rank"].as_i64()),
        (Some(5), Some(1))
    );
    assert_eq!(snap["subjects"][0]["subject"]["classAverage"], 83.0);
    assert_eq!(snap["rekap"][fx.sub_math.to_string()]["7-ganjil"], 88.0);
    Ok(())
}

async fn setup_mixed_published_rank_fixture(
    pool: &PgPool,
) -> Result<
    (report_cards_and_rapor_tests::helpers::TestCtx, ClassFixture),
    Box<dyn std::error::Error>,
> {
    let mut fx = build_class_fixture("Ganjil");
    let (sub_extra, ta_extra) = (Uuid::new_v4(), Uuid::new_v4());
    fx.world.teaching_assignments.insert(
        ta_extra,
        make_assignment(
            ta_extra,
            fx.cls_id,
            sub_extra,
            fx.sem_id,
            (fx.grade_id, fx.ay_id),
            "IPA",
            Some(75),
        ),
    );
    seed_submission(
        pool,
        fx.ta_fiqh,
        &[(fx.enr_a, 90.0, None), (fx.enr_b, 90.0, None)],
    )
    .await?;
    seed_submission(
        pool,
        fx.ta_math,
        &[(fx.enr_a, 90.0, None), (fx.enr_b, 90.0, None)],
    )
    .await?;
    seed_submission(pool, ta_extra, &[(fx.enr_a, 90.0, None)]).await?;
    let world = std::mem::take(&mut fx.world);
    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), all_perms());
    let ctx = setup_app(pool.clone(), world, identity, None).await?;
    Ok((ctx, fx))
}

#[sqlx::test(migrations = "./migrations")]
async fn classroom_ranks_divide_by_distinct_subjects_including_published_without_mutating_published(
    pool: PgPool,
) -> TestResult {
    let (ctx, fx) = setup_mixed_published_rank_fixture(&pool).await?;
    let (_, gen_a) = post(
        &ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": fx.enr_a }),
    )
    .await?;
    let id_a = gen_a["data"]["id"].as_str().ok_or("id_a")?;
    assert_eq!(
        patch(
            &ctx.app,
            &format!("/student-report-cards/{id_a}/publish"),
            Some("admin"),
            None
        )
        .await?
        .0,
        StatusCode::OK
    );
    let pub_before: (Option<f64>, Option<i32>, Option<Value>) = sqlx::query_as(
        "SELECT total_average, rank, rapor_snapshot FROM report_cards WHERE enrollment_id = $1",
    )
    .bind(fx.enr_a)
    .fetch_one(&pool)
    .await?;

    let (st_b, gen_b) = post(
        &ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": fx.enr_b }),
    )
    .await?;
    assert_eq!(st_b, StatusCode::CREATED);
    assert_eq!(gen_b["data"]["totalAverage"], 60.0);
    assert_eq!(gen_b["data"]["rank"], 2);
    let pub_after: (Option<f64>, Option<i32>, Option<Value>) = sqlx::query_as(
        "SELECT total_average, rank, rapor_snapshot FROM report_cards WHERE enrollment_id = $1",
    )
    .bind(fx.enr_a)
    .fetch_one(&pool)
    .await?;
    assert_eq!(pub_after, pub_before);

    let (st_rapor, rapor) = get(
        &ctx.app,
        &format!(
            "/report-card-formats/classrooms/{}/data?semesterId={}",
            fx.cls_id, fx.sem_id
        ),
        Some("admin"),
    )
    .await?;
    assert_eq!(st_rapor, StatusCode::OK);
    let stu_b = rapor["data"]["students"]
        .as_array()
        .and_then(|arr| {
            arr.iter()
                .find(|s| s["enrollmentId"] == fx.enr_b.to_string())
        })
        .ok_or("missing student b")?;
    assert_eq!(stu_b["average"], 60.0);
    assert_eq!(stu_b["rank"], 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn my_report_card_detail_exposes_frozen_snapshot_sections(pool: PgPool) -> TestResult {
    let mut fx = build_class_fixture("ODD");
    let extra_id = attach_signers_and_rosters(&mut fx);
    seed_submission(&pool, fx.ta_math, &[(fx.enr_a, 88.0, None)]).await?;
    seed_submission(&pool, fx.ta_fiqh, &[(fx.enr_a, 92.0, None)]).await?;
    seed_cocurricular_and_attendance(&pool, &fx).await?;
    sqlx::query(
        "INSERT INTO extracurricular_scores \
         (extracurricular_id, enrollment_id, semester_id, grade, description) \
         VALUES ($1, $2, $3, 'A', 'Sangat aktif')",
    )
    .bind(extra_id)
    .bind(fx.enr_a)
    .bind(fx.sem_id)
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO homeroom_records \
         (enrollment_id, extracurriculars, worship_conduct, moral_conduct, \
          sick_days, excused_days, absent_days, homeroom_note) \
         VALUES ($1, '[]'::jsonb, 'A', 'B', 3, 1, 0, 'Terus tingkatkan prestasi')",
    )
    .bind(fx.enr_a)
    .execute(&pool)
    .await?;

    let world = std::mem::take(&mut fx.world);
    let identity = MockIdentityPort::new()
        .with_user("admin", Uuid::new_v4(), all_perms())
        .with_user("student", fx.user_a, &["report-cards.read-own"]);
    let ctx = setup_app(pool, world, identity, None).await?;

    let (st_gen, generated) = post(
        &ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": fx.enr_a }),
    )
    .await?;
    assert_eq!(st_gen, StatusCode::CREATED);
    let card_id = generated["data"]["id"].as_str().ok_or("card_id")?;

    let (st_pub, _) = patch(
        &ctx.app,
        &format!("/student-report-cards/{card_id}/publish"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_pub, StatusCode::OK);

    let (st_detail, detail) = get(
        &ctx.app,
        &format!("/student-report-cards/me/{card_id}/detail"),
        Some("student"),
    )
    .await?;
    assert_eq!(st_detail, StatusCode::OK);
    let data = &detail["data"];
    assert_eq!(data["attendance"]["SICK"], 3);
    assert_eq!(data["attendance"]["EXCUSED"], 1);
    assert_eq!(data["attendance"]["ABSENT"], 0);
    assert_eq!(data["employeeNote"], "Terus tingkatkan prestasi");
    assert!(data["personality"].as_array().ok_or("personality")?.len() >= 2);
    assert_eq!(data["extracurriculars"][0]["name"], "Pramuka");
    assert_eq!(data["cocurriculars"][0]["dimension"], "Cinta Ilmu");
    assert_eq!(data["achievements"][0]["name"], "Olimpiade Sains");
    assert_eq!(data["classSize"], 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn my_learning_summary_returns_live_student_sections(pool: PgPool) -> TestResult {
    let mut fx = build_class_fixture("ODD");
    let extra_id = attach_signers_and_rosters(&mut fx);
    seed_cocurricular_and_attendance(&pool, &fx).await?;
    sqlx::query(
        "INSERT INTO extracurricular_scores \
         (extracurricular_id, enrollment_id, semester_id, grade, description) \
         VALUES ($1, $2, $3, 'A', 'Sangat aktif')",
    )
    .bind(extra_id)
    .bind(fx.enr_a)
    .bind(fx.sem_id)
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO homeroom_records \
         (enrollment_id, extracurriculars, worship_conduct, moral_conduct, \
          sick_days, excused_days, absent_days, homeroom_note, cocurricular_note) \
         VALUES ($1, '[]'::jsonb, 'A', 'B', 2, 1, 0, 'Terus semangat', 'Sangat kooperatif')",
    )
    .bind(fx.enr_a)
    .execute(&pool)
    .await?;

    let world = std::mem::take(&mut fx.world);
    let identity = MockIdentityPort::new()
        .with_user("student", fx.user_a, &["student-scores.read-own"])
        .with_user("rapor_only", fx.user_a, &["report-cards.read-own"])
        .with_user("no_perm", fx.user_a, &[]);
    let ctx = setup_app(pool, world, identity, None).await?;

    let (st_forbidden, _) = get(
        &ctx.app,
        "/student-report-cards/me/learning-summary",
        Some("no_perm"),
    )
    .await?;
    assert_eq!(st_forbidden, StatusCode::FORBIDDEN);

    let (st_rapor_only, _) = get(
        &ctx.app,
        "/student-report-cards/me/learning-summary",
        Some("rapor_only"),
    )
    .await?;
    assert_eq!(st_rapor_only, StatusCode::FORBIDDEN);

    let (st_scores_only_on_rapor, _) =
        get(&ctx.app, "/student-report-cards/me", Some("student")).await?;
    assert_eq!(st_scores_only_on_rapor, StatusCode::FORBIDDEN);

    let (st_rapor_list, _) = get(&ctx.app, "/student-report-cards/me", Some("rapor_only")).await?;
    assert_eq!(st_rapor_list, StatusCode::OK);

    let (st, body) = get(
        &ctx.app,
        "/student-report-cards/me/learning-summary",
        Some("student"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let data = &body["data"];
    assert_eq!(data["semesterId"], fx.sem_id.to_string());
    assert_eq!(data["academicYearName"], "2026/2027");
    assert_eq!(data["semesterName"], "Ganjil");
    assert_eq!(data["classroomCode"], "7A");
    assert_eq!(data["absence"]["sickDays"], 2);
    assert_eq!(data["absence"]["excusedDays"], 1);
    assert_eq!(data["absence"]["absentDays"], 0);
    assert_eq!(data["homeroomNote"], "Terus semangat");
    assert_eq!(data["cocurricularNote"], "Sangat kooperatif");
    assert!(data["personality"].as_array().ok_or("personality")?.len() >= 2);
    assert_eq!(data["extracurriculars"][0]["name"], "Pramuka");
    assert_eq!(data["extracurriculars"][0]["predicate"], "A");
    assert_eq!(data["cocurriculars"][0]["dimension"], "Cinta Ilmu");
    assert_eq!(data["achievements"][0]["name"], "Olimpiade Sains");
    Ok(())
}
