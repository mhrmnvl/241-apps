mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn insert_year(
    pool: &PgPool,
    name: &str,
    start_year: i32,
    is_active: bool,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active, deleted_at)
         VALUES ($1, $2, $3, CASE WHEN $4 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(name)
    .bind(start_year)
    .bind(is_active)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_grade(
    pool: &PgPool,
    level: i32,
    name: &str,
    is_active: bool,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO grades (level, name, is_active, deleted_at)
         VALUES ($1, $2, $3, CASE WHEN $4 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(level)
    .bind(name)
    .bind(is_active)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_curriculum(
    pool: &PgPool,
    year_id: Uuid,
    name: &str,
    is_active: bool,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO curricula (academic_year_id, name, is_active, deleted_at)
         VALUES ($1, $2, $3, CASE WHEN $4 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(year_id)
    .bind(name)
    .bind(is_active)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_subject(
    pool: &PgPool,
    code: Option<&str>,
    name: &str,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO subjects (code, name, deleted_at)
         VALUES ($1, $2, CASE WHEN $3 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(code)
    .bind(name)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_extracurricular(
    pool: &PgPool,
    name: &str,
    description: Option<&str>,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO extracurriculars (name, description, deleted_at)
         VALUES ($1, $2, CASE WHEN $3 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(name)
    .bind(description)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_classroom(
    pool: &PgPool,
    year_id: Uuid,
    grade_id: Uuid,
    code: &str,
    name: Option<&str>,
    is_active: bool,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity, is_active, deleted_at)
         VALUES ($1, $2, $3, $4, 32, $5, CASE WHEN $6 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(year_id)
    .bind(grade_id)
    .bind(code)
    .bind(name)
    .bind(is_active)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn link_grade_year(
    pool: &PgPool,
    grade_id: Uuid,
    year_id: Uuid,
    curriculum_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO grade_academic_years (grade_id, academic_year_id, curriculum_id)
         VALUES ($1, $2, $3)",
    )
    .bind(grade_id)
    .bind(year_id)
    .bind(curriculum_id)
    .execute(pool)
    .await?;
    Ok(())
}

async fn link_curriculum_subject(
    pool: &PgPool,
    curriculum_id: Uuid,
    subject_id: Uuid,
    deleted: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO curriculum_subjects (curriculum_id, subject_id, deleted_at)
         VALUES ($1, $2, CASE WHEN $3 THEN now() ELSE NULL END)",
    )
    .bind(curriculum_id)
    .bind(subject_id)
    .bind(deleted)
    .execute(pool)
    .await?;
    Ok(())
}

async fn insert_layout(
    pool: &PgPool,
    grade_id: Uuid,
    subject_id: Uuid,
    parent_label: Option<&str>,
    sort_order: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO grade_subject_layouts (grade_id, subject_id, parent_label, sort_order)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(grade_id)
    .bind(subject_id)
    .bind(parent_label)
    .bind(sort_order)
    .execute(pool)
    .await?;
    Ok(())
}

struct SeededSummaryFixture {
    year_active: Uuid,
    g7: Uuid,
    g8: Uuid,
    g9: Uuid,
    cur_merdeka: Uuid,
    cur_k13: Uuid,
    ext_futsal: Uuid,
    ext_pramuka: Uuid,
}

struct SeededSubjects {
    math: Uuid,
    fiqih: Uuid,
    indo: Uuid,
    nahwu: Uuid,
    stale: Uuid,
    deleted: Uuid,
    removed_cs: Uuid,
}

async fn seed_subjects(pool: &PgPool) -> Result<SeededSubjects, sqlx::Error> {
    Ok(SeededSubjects {
        math: insert_subject(pool, Some("MTK"), "Matematika", false).await?,
        fiqih: insert_subject(pool, Some("FQH"), "Fiqih", false).await?,
        indo: insert_subject(pool, None, "Bahasa Indonesia", false).await?,
        nahwu: insert_subject(pool, Some("NHW"), "Nahwu", false).await?,
        stale: insert_subject(pool, Some("STL"), "Mapel Non Kurikulum", false).await?,
        deleted: insert_subject(pool, Some("DEL"), "Mapel Dihapus", true).await?,
        removed_cs: insert_subject(pool, Some("RMV"), "Mapel Keluar", false).await?,
    })
}

async fn seed_curriculum_subjects(
    pool: &PgPool,
    cur_merdeka: Uuid,
    cur_k13: Uuid,
    subs: &SeededSubjects,
) -> Result<(), sqlx::Error> {
    link_curriculum_subject(pool, cur_merdeka, subs.math, false).await?;
    link_curriculum_subject(pool, cur_merdeka, subs.fiqih, false).await?;
    link_curriculum_subject(pool, cur_merdeka, subs.indo, false).await?;
    link_curriculum_subject(pool, cur_merdeka, subs.deleted, false).await?;
    link_curriculum_subject(pool, cur_merdeka, subs.removed_cs, true).await?;
    link_curriculum_subject(pool, cur_k13, subs.math, false).await?;
    link_curriculum_subject(pool, cur_k13, subs.nahwu, false).await?;
    Ok(())
}

async fn seed_layouts(
    pool: &PgPool,
    g7: Uuid,
    g8: Uuid,
    g9: Uuid,
    subs: &SeededSubjects,
) -> Result<(), sqlx::Error> {
    insert_layout(pool, g7, subs.stale, Some("Peminatan"), 0).await?;
    insert_layout(pool, g7, subs.deleted, Some("Diniyah"), 1).await?;
    insert_layout(pool, g7, subs.fiqih, Some("Diniyah"), 2).await?;
    insert_layout(pool, g7, subs.math, None, 3).await?;
    insert_layout(pool, g8, subs.math, Some("   "), 1).await?;
    insert_layout(pool, g8, subs.nahwu, Some("Diniyah"), 2).await?;
    insert_layout(pool, g9, subs.deleted, Some("Diniyah"), 0).await?;
    insert_layout(pool, g9, subs.stale, None, 1).await?;
    Ok(())
}

struct SeededGrades {
    g7: Uuid,
    g8: Uuid,
    g9: Uuid,
    g10_inactive: Uuid,
    g11_deleted: Uuid,
}

async fn seed_grades(pool: &PgPool) -> Result<SeededGrades, sqlx::Error> {
    Ok(SeededGrades {
        g8: insert_grade(pool, 8, "Kelas VIII", true, false).await?,
        g7: insert_grade(pool, 7, "Kelas VII", true, false).await?,
        g9: insert_grade(pool, 9, "Kelas IX", true, false).await?,
        g10_inactive: insert_grade(pool, 10, "Kelas X", false, false).await?,
        g11_deleted: insert_grade(pool, 11, "Kelas XI", true, true).await?,
    })
}

async fn seed_classrooms(
    pool: &PgPool,
    year_active: Uuid,
    year_old: Uuid,
    grades: &SeededGrades,
) -> Result<(), sqlx::Error> {
    insert_classroom(pool, year_active, grades.g8, "VIII-A", None, true, false).await?;
    insert_classroom(
        pool,
        year_active,
        grades.g7,
        "VII-B",
        Some("Tahfidz"),
        true,
        false,
    )
    .await?;
    insert_classroom(pool, year_active, grades.g7, "VII-A", None, true, false).await?;
    insert_classroom(pool, year_active, grades.g7, "VII-C", None, false, false).await?;
    insert_classroom(pool, year_active, grades.g7, "VII-D", None, true, true).await?;
    insert_classroom(
        pool,
        year_active,
        grades.g10_inactive,
        "X-A",
        None,
        true,
        false,
    )
    .await?;
    insert_classroom(
        pool,
        year_active,
        grades.g11_deleted,
        "XI-A",
        None,
        true,
        false,
    )
    .await?;
    insert_classroom(pool, year_old, grades.g7, "OLD-A", None, true, false).await?;
    Ok(())
}

async fn seed_extracurriculars(pool: &PgPool) -> Result<(Uuid, Uuid), sqlx::Error> {
    let ext_pramuka = insert_extracurricular(pool, "Pramuka", Some("Kepanduan"), false).await?;
    let ext_futsal = insert_extracurricular(pool, "Futsal", None, false).await?;
    insert_extracurricular(pool, "Robotika", Some("Dihapus"), true).await?;
    Ok((ext_futsal, ext_pramuka))
}

async fn seed_grade_year_links(
    pool: &PgPool,
    year_active: Uuid,
    year_old: Uuid,
    grades: &SeededGrades,
    curricula: (Uuid, Uuid, Uuid, Uuid),
) -> Result<(), sqlx::Error> {
    let (cur_merdeka, cur_k13, cur_inactive, cur_old) = curricula;
    link_grade_year(pool, grades.g8, year_active, cur_k13).await?;
    link_grade_year(pool, grades.g7, year_active, cur_merdeka).await?;
    link_grade_year(pool, grades.g9, year_active, cur_inactive).await?;
    link_grade_year(pool, grades.g10_inactive, year_active, cur_merdeka).await?;
    link_grade_year(pool, grades.g7, year_old, cur_old).await?;
    Ok(())
}

async fn seed_rich_summary(pool: &PgPool) -> Result<SeededSummaryFixture, sqlx::Error> {
    let year_active = insert_year(pool, "2025/2026", 2025, true, false).await?;
    let year_old = insert_year(pool, "2024/2025", 2024, false, false).await?;
    let grades = seed_grades(pool).await?;
    let cur_merdeka =
        insert_curriculum(pool, year_active, "Kurikulum Merdeka", true, false).await?;
    let cur_k13 = insert_curriculum(pool, year_active, "K13 Pesantren", true, false).await?;
    let cur_inactive = insert_curriculum(pool, year_active, "Kurikulum Lama", false, false).await?;
    let cur_old = insert_curriculum(pool, year_old, "Kurikulum 2024", true, false).await?;

    seed_grade_year_links(
        pool,
        year_active,
        year_old,
        &grades,
        (cur_merdeka, cur_k13, cur_inactive, cur_old),
    )
    .await?;
    let subs = seed_subjects(pool).await?;
    seed_curriculum_subjects(pool, cur_merdeka, cur_k13, &subs).await?;
    seed_layouts(pool, grades.g7, grades.g8, grades.g9, &subs).await?;
    seed_classrooms(pool, year_active, year_old, &grades).await?;
    let (ext_futsal, ext_pramuka) = seed_extracurriculars(pool).await?;

    Ok(SeededSummaryFixture {
        year_active,
        g7: grades.g7,
        g8: grades.g8,
        g9: grades.g9,
        cur_merdeka,
        cur_k13,
        ext_futsal,
        ext_pramuka,
    })
}

fn expected_rich_grades(f: &SeededSummaryFixture) -> Value {
    json!([
        {
            "id": f.g7,
            "name": "Kelas VII",
            "level": 7,
            "curriculumName": "Kurikulum Merdeka",
            "subjectGroups": [
                {
                    "label": "Diniyah",
                    "subjects": [{ "code": "FQH", "name": "Fiqih" }]
                },
                {
                    "label": "Umum & Utama",
                    "subjects": [
                        { "code": "MTK", "name": "Matematika" },
                        { "code": null, "name": "Bahasa Indonesia" }
                    ]
                }
            ]
        },
        {
            "id": f.g8,
            "name": "Kelas VIII",
            "level": 8,
            "curriculumName": "K13 Pesantren",
            "subjectGroups": [
                {
                    "label": "Umum & Utama",
                    "subjects": [{ "code": "MTK", "name": "Matematika" }]
                },
                {
                    "label": "Diniyah",
                    "subjects": [{ "code": "NHW", "name": "Nahwu" }]
                }
            ]
        },
        {
            "id": f.g9,
            "name": "Kelas IX",
            "level": 9,
            "curriculumName": null,
            "subjectGroups": [
                {
                    "label": "Umum & Utama",
                    "subjects": [{ "code": "STL", "name": "Mapel Non Kurikulum" }]
                }
            ]
        }
    ])
}

fn expected_rich_summary(f: &SeededSummaryFixture) -> Value {
    json!({
        "academicYear": { "name": "2025/2026" },
        "curricula": ["Kurikulum Merdeka", "K13 Pesantren"],
        "primaryCurriculumName": "Kurikulum Merdeka",
        "classroomCount": 3,
        "classrooms": ["VII-A", "VII-B (Tahfidz)", "VIII-A"],
        "subjectCount": 5,
        "grades": expected_rich_grades(f),
        "extracurriculars": [
            { "id": f.ext_futsal, "name": "Futsal", "description": null },
            { "id": f.ext_pramuka, "name": "Pramuka", "description": "Kepanduan" }
        ]
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_public_summary_without_active_year_still_returns_extracurriculars(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());

    let (s_missing, _) = send_json(
        &app.router,
        Method::GET,
        "/academic-public/summary",
        None,
        None,
        None,
    )
    .await?;
    let (s_wrong, _) = send_json(
        &app.router,
        Method::GET,
        "/academic-public/summary",
        None,
        Some("wrong-token"),
        None,
    )
    .await?;
    assert_eq!(s_missing, StatusCode::UNAUTHORIZED);
    assert_eq!(s_wrong, StatusCode::UNAUTHORIZED);

    insert_year(&pool, "2024/2025", 2024, false, false).await?;
    insert_year(&pool, "2025/2026", 2025, true, true).await?;
    let ext_tahfidz =
        insert_extracurricular(&pool, "Tahfidz", Some("Hafalan Al-Quran"), false).await?;
    let ext_kaligrafi = insert_extracurricular(&pool, "Kaligrafi", None, false).await?;
    insert_extracurricular(&pool, "Robotika", Some("Dihapus"), true).await?;

    let (status, body) = app
        .internal(Method::GET, "/academic-public/summary", None)
        .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["statusCode"], 200);
    assert_eq!(body["message"], "Success");
    assert_eq!(
        body["data"],
        json!({
            "academicYear": null,
            "curricula": [],
            "primaryCurriculumName": null,
            "classroomCount": 0,
            "classrooms": [],
            "subjectCount": 0,
            "grades": [],
            "extracurriculars": [
                { "id": ext_kaligrafi, "name": "Kaligrafi", "description": null },
                { "id": ext_tahfidz, "name": "Tahfidz", "description": "Hafalan Al-Quran" }
            ]
        })
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_public_summary_groups_subjects_default_label_and_curriculum_fallback(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    let f = seed_rich_summary(&pool).await?;

    let (status, body) = app
        .internal(Method::GET, "/academic-public/summary", None)
        .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"], expected_rich_summary(&f));

    sqlx::query("UPDATE curricula SET is_active = false WHERE id = ANY($1)")
        .bind([f.cur_merdeka, f.cur_k13])
        .execute(&pool)
        .await?;
    insert_curriculum(&pool, f.year_active, "Kurikulum Tahun Aktif B", true, false).await?;
    insert_curriculum(&pool, f.year_active, "Kurikulum Tahun Aktif A", true, false).await?;
    insert_curriculum(&pool, f.year_active, "Kurikulum Dihapus", true, true).await?;

    let (fallback_status, fallback_body) = app
        .internal(Method::GET, "/academic-public/summary", None)
        .await?;
    assert_eq!(fallback_status, StatusCode::OK);
    assert_eq!(
        fallback_body["data"]["curricula"],
        json!(["Kurikulum Tahun Aktif A", "Kurikulum Tahun Aktif B"])
    );
    assert_eq!(
        fallback_body["data"]["primaryCurriculumName"],
        json!("Kurikulum Tahun Aktif A")
    );
    assert_eq!(
        fallback_body["data"]["grades"][0]["curriculumName"],
        Value::Null
    );
    assert_eq!(
        fallback_body["data"]["grades"][0]["subjectGroups"][0]["label"],
        "Peminatan"
    );
    Ok(())
}

#[test]
fn academic_public_openapi_registers_summary_path_and_schemas() {
    let mut doc = utoipa::openapi::OpenApi::default();
    academic_service::modules::merge_openapi(&mut doc);

    let path = doc.paths.paths.get("/academic-public/summary");
    assert!(path.is_some_and(|item| item.get.is_some()));

    let schemas = doc
        .components
        .as_ref()
        .map(|components| &components.schemas);
    for name in [
        "AcademicPublicSummaryDto",
        "AcademicPublicYearDto",
        "AcademicPublicGradeDto",
        "AcademicPublicSubjectGroupDto",
        "AcademicPublicSubjectDto",
        "AcademicPublicExtracurricularDto",
    ] {
        assert!(
            schemas.is_some_and(|map| map.contains_key(name)),
            "missing OpenAPI schema {name}"
        );
    }
}
