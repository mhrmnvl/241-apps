mod common;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use assessment_service::app::build_router;
use assessment_service::config::{
    AssessmentConfig, DEFAULT_BULK_REQUEST_TIMEOUT_SECS, DEFAULT_PORT,
};
use assessment_service::openapi::build_openapi_document;
use assessment_service::shared::pagination::LocalPaginationParams;
use assessment_service::shared::types::{
    AssessmentType, AttendanceStatus, CocurricularLevel, PredicateLetter, PrintSchoolHeader,
    PromotionStatus, ScaleBand, SignerDto, SignersDto,
};
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use common::{MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state};
use platform_core::auth::HasIdentityPort;
use platform_core::config::ConfigError;
use platform_core::provisioning::HasProvisioningToken;
use platform_core::time::jakarta_tz;
use serde_json::Value;
use sqlx::PgPool;
use sqlx::postgres::PgQueryResult;
use tower::ServiceExt as _;

const EXPECTED_TABLES: [&str; 19] = [
    "assessment_weights",
    "assessment_items",
    "student_scores",
    "score_submissions",
    "attendances",
    "report_cards",
    "report_card_subjects",
    "exam_scores",
    "rdm_settings",
    "homeroom_records",
    "rapor_format_settings",
    "extracurricular_scores",
    "cocurricular_teachers",
    "cocurricular_activities",
    "cocurricular_scores",
    "rdm_accounts",
    "rdm_pushes",
    "persis_report_settings",
    "persis_report_packages",
];

fn base_env() -> HashMap<&'static str, String> {
    HashMap::from([
        (
            "DATABASE_URL",
            "postgresql://mts241:mts241@127.0.0.1:5433/assessment".to_owned(),
        ),
        ("IDENTITY_SERVICE_URL", "http://127.0.0.1:3000".to_owned()),
        ("ACADEMIC_SERVICE_URL", "http://127.0.0.1:3200".to_owned()),
        ("STUDENT_SERVICE_URL", "http://127.0.0.1:3900".to_owned()),
        ("HR_SERVICE_URL", "http://127.0.0.1:3400".to_owned()),
        ("PRESENCE_SERVICE_URL", "http://127.0.0.1:3500".to_owned()),
        ("PROVISIONING_SERVICE_TOKEN", "9e8f7a6b".repeat(8)),
    ])
}

fn assert_pg_code(result: Result<PgQueryResult, sqlx::Error>, expected: &str) -> TestResult {
    match result {
        Err(err) => {
            let code = err
                .as_database_error()
                .and_then(sqlx::error::DatabaseError::code);
            assert_eq!(code.as_deref(), Some(expected));
            Ok(())
        }
        Ok(_) => Err(format!("expected PostgreSQL error code {expected}").into()),
    }
}

#[test]
fn config_parses_defaults_clamps_timeout_and_reads_optional_principal_role_code() -> TestResult {
    assert_eq!(DEFAULT_PORT, 4000);
    assert_eq!(DEFAULT_BULK_REQUEST_TIMEOUT_SECS, 60);

    let env = base_env();
    let cfg = AssessmentConfig::from_env_with(|key| env.get(key).cloned())?;
    assert_default_config_values(&cfg);
    assert_config_timeout_and_principal_variants()?;
    assert_config_missing_and_invalid_vars();
    Ok(())
}

fn assert_default_config_values(cfg: &AssessmentConfig) {
    assert_eq!(cfg.platform.port, 4000);
    assert_eq!(cfg.platform.tokio_worker_threads, 1);
    assert_eq!(cfg.platform.school_time_zone, jakarta_tz());
    assert_eq!(cfg.platform.db.max_connections, 5);
    assert_eq!(cfg.academic_service_url, "http://127.0.0.1:3200");
    assert_eq!(cfg.student_service_url, "http://127.0.0.1:3900");
    assert_eq!(cfg.hr_service_url, "http://127.0.0.1:3400");
    assert_eq!(cfg.presence_service_url, "http://127.0.0.1:3500");
    assert_eq!(cfg.principal_role_code, None);
    assert_eq!(cfg.profile_lookup_cache_ttl, Duration::from_millis(60_000));
    assert_eq!(cfg.profile_lookup_cache_max_entries, 2_000);
    assert_eq!(cfg.upstream_timeout, Duration::from_millis(10_000));
    assert_eq!(cfg.bulk_request_timeout, Duration::from_secs(60));
    assert_default_rdm_config(cfg);
}

fn assert_default_rdm_config(cfg: &AssessmentConfig) {
    assert!(!cfg.rdm.configured());
    assert_eq!(cfg.rdm.base_url(), None);
    assert_eq!(cfg.rdm.key_bytes(), None);
}

#[test]
fn rdm_push_config_validates_url_key_length_and_redacts_secret_in_debug() -> TestResult {
    let valid_key = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
    let mut env = base_env();
    env.insert("RDM_BASE_URL", "http://rdm41-web-1///".to_owned());
    env.insert("RDM_CREDENTIAL_KEY", valid_key.to_owned());
    let cfg = AssessmentConfig::from_env_with(|key| env.get(key).cloned())?;
    assert!(cfg.rdm.configured());
    assert_eq!(cfg.rdm.base_url(), Some("http://rdm41-web-1"));
    assert_eq!(cfg.rdm.key_bytes(), Some(&[1u8; 32]));
    assert!(!format!("{cfg:?}").contains(valid_key));

    let mut only_url = base_env();
    only_url.insert("RDM_BASE_URL", "https://rdm.example.com".to_owned());
    let partial = AssessmentConfig::from_env_with(|key| only_url.get(key).cloned())?;
    assert!(!partial.rdm.configured());

    let mut bad_url = base_env();
    bad_url.insert("RDM_BASE_URL", "ftp://rdm.example.com".to_owned());
    assert!(matches!(
        AssessmentConfig::from_env_with(|key| bad_url.get(key).cloned()),
        Err(ConfigError::Invalid("RDM_BASE_URL", _))
    ));

    let mut short_key = base_env();
    short_key.insert("RDM_CREDENTIAL_KEY", "AQEBAQ==".to_owned());
    assert!(matches!(
        AssessmentConfig::from_env_with(|key| short_key.get(key).cloned()),
        Err(ConfigError::Invalid("RDM_CREDENTIAL_KEY", _))
    ));

    let mut bad_b64 = base_env();
    bad_b64.insert("RDM_CREDENTIAL_KEY", "not!valid!base64!".to_owned());
    assert!(matches!(
        AssessmentConfig::from_env_with(|key| bad_b64.get(key).cloned()),
        Err(ConfigError::Invalid("RDM_CREDENTIAL_KEY", _))
    ));
    Ok(())
}

fn assert_config_timeout_and_principal_variants() -> TestResult {
    let mut low = base_env();
    low.insert("BULK_REQUEST_TIMEOUT_SECS", "5".to_owned());
    low.insert("PRINCIPAL_ROLE_CODE", "   ".to_owned());
    let low_cfg = AssessmentConfig::from_env_with(|key| low.get(key).cloned())?;
    assert_eq!(low_cfg.bulk_request_timeout, Duration::from_secs(15));
    assert_eq!(low_cfg.principal_role_code, None);

    let mut high = base_env();
    high.insert("BULK_REQUEST_TIMEOUT_SECS", "999".to_owned());
    high.insert("PRINCIPAL_ROLE_CODE", "  HEAD_MADRASAH  ".to_owned());
    let high_cfg = AssessmentConfig::from_env_with(|key| high.get(key).cloned())?;
    assert_eq!(high_cfg.bulk_request_timeout, Duration::from_secs(300));
    assert_eq!(
        high_cfg.principal_role_code.as_deref(),
        Some("HEAD_MADRASAH")
    );
    Ok(())
}

fn assert_config_missing_and_invalid_vars() {
    for required_key in [
        "DATABASE_URL",
        "IDENTITY_SERVICE_URL",
        "ACADEMIC_SERVICE_URL",
        "STUDENT_SERVICE_URL",
        "HR_SERVICE_URL",
        "PRESENCE_SERVICE_URL",
        "PROVISIONING_SERVICE_TOKEN",
    ] {
        let mut missing = base_env();
        missing.remove(required_key);
        let err = AssessmentConfig::from_env_with(|key| missing.get(key).cloned());
        assert!(matches!(err, Err(ConfigError::Missing(k)) if k == required_key));

        let mut blank = base_env();
        blank.insert(required_key, "   ".to_owned());
        let err_blank = AssessmentConfig::from_env_with(|key| blank.get(key).cloned());
        assert!(matches!(err_blank, Err(ConfigError::Missing(k)) if k == required_key));
    }

    let mut invalid = base_env();
    invalid.insert("BULK_REQUEST_TIMEOUT_SECS", "bad-number".to_owned());
    let err = AssessmentConfig::from_env_with(|key| invalid.get(key).cloned());
    assert!(matches!(
        err,
        Err(ConfigError::Invalid("BULK_REQUEST_TIMEOUT_SECS", _))
    ));
}

#[test]
fn pagination_clamps_limit_between_1_and_1000() {
    let default_page = LocalPaginationParams {
        page: None,
        limit: None,
    }
    .normalize_default(10);
    assert_eq!(default_page.page, 1);
    assert_eq!(default_page.limit, 10);
    assert_eq!(default_page.offset, 0);

    let zero_clamped = LocalPaginationParams {
        page: Some(0),
        limit: Some(0),
    }
    .normalize_default(20);
    assert_eq!(zero_clamped.page, 1);
    assert_eq!(zero_clamped.limit, 1);
    assert_eq!(zero_clamped.offset, 0);

    let max_clamped = LocalPaginationParams {
        page: Some(3),
        limit: Some(5000),
    }
    .normalize_default(20);
    assert_eq!(max_clamped.page, 3);
    assert_eq!(max_clamped.limit, 1000);
    assert_eq!(max_clamped.offset, 2000);

    let custom_default = LocalPaginationParams {
        page: Some(2),
        limit: None,
    }
    .normalize_default(25);
    assert_eq!(custom_default.page, 2);
    assert_eq!(custom_default.limit, 25);
    assert_eq!(custom_default.offset, 25);
}

#[test]
fn shared_types_serialize_screaming_snake_case_and_parse_db_values() -> TestResult {
    assert_eq!(
        serde_json::to_string(&AssessmentType::Practical)?,
        "\"PRACTICAL\""
    );
    assert_eq!(AssessmentType::from_db("MIDTERM")?, AssessmentType::Midterm);
    assert_eq!(AttendanceStatus::from_db("SICK")?, AttendanceStatus::Sick);
    assert_eq!(PredicateLetter::from_db("A")?, PredicateLetter::A);
    assert_eq!(
        PromotionStatus::from_db("RETAINED")?,
        PromotionStatus::Retained
    );
    assert_eq!(CocurricularLevel::from_db("SB")?, CocurricularLevel::Sb);

    let band = ScaleBand {
        min_score: 90.0,
        letter: PredicateLetter::A,
        label: "Sangat Baik".to_owned(),
    };
    let band_json = serde_json::to_value(&band)?;
    assert_eq!(band_json["letter"], "A");

    let header = PrintSchoolHeader {
        name: Some("MTs Persis 241".to_owned()),
        address_lines: vec!["Kp. Baru".to_owned()],
    };
    assert_eq!(
        serde_json::to_value(&header)?["addressLines"][0],
        "Kp. Baru"
    );

    let signers = SignersDto {
        principal: SignerDto {
            name: None,
            number_label: "NUPTK".to_owned(),
            number: None,
        },
        homeroom: SignerDto {
            name: Some("Ustadz Ahmad".to_owned()),
            number_label: "NIP".to_owned(),
            number: Some("12345".to_owned()),
        },
    };
    let signers_json = serde_json::to_value(&signers)?;
    assert_eq!(signers_json["principal"]["numberLabel"], "NUPTK");
    assert_eq!(signers_json["homeroom"]["name"], "Ustadz Ahmad");
    Ok(())
}

async fn assert_tables_columns_and_rdm_seed(pool: &PgPool) -> TestResult {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_name <> '_sqlx_migrations'",
    )
    .fetch_all(pool)
    .await?;
    assert_eq!(tables.len(), 19);
    let table_set: HashSet<&str> = tables.iter().map(String::as_str).collect();
    for expected in EXPECTED_TABLES {
        assert!(table_set.contains(expected), "missing table {expected}");
    }
    assert!(!table_set.contains("rapor_format_subject_layouts"));

    let parent_note_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM information_schema.columns \
         WHERE table_schema = 'public' AND table_name = 'homeroom_records' AND column_name = 'parent_note')",
    )
    .fetch_one(pool)
    .await?;
    assert!(!parent_note_exists);

    let (sumatif_types, sas_type): (Vec<String>, String) =
        sqlx::query_as("SELECT sumatif_types, sas_type FROM rdm_settings WHERE id = 1")
            .fetch_one(pool)
            .await?;
    assert_eq!(
        sumatif_types,
        vec!["DAILY", "ASSIGNMENT", "PRACTICAL", "MIDTERM"]
    );
    assert_eq!(sas_type, "FINAL");
    Ok(())
}

async fn assert_enum_checks(pool: &PgPool) -> TestResult {
    let bad_weight_type = sqlx::query(
        "INSERT INTO assessment_weights (teaching_assignment_id, type, weight) \
         VALUES (gen_random_uuid(), 'QUIZ', 20)",
    )
    .execute(pool)
    .await;
    assert_pg_code(bad_weight_type, "23514")?;

    let bad_item_type = sqlx::query(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type) \
         VALUES (gen_random_uuid(), 'Tugas 1', 'UNKNOWN')",
    )
    .execute(pool)
    .await;
    assert_pg_code(bad_item_type, "23514")?;

    let bad_attendance = sqlx::query(
        "INSERT INTO attendances (enrollment_id, date, status) \
         VALUES (gen_random_uuid(), '2026-10-01', 'SKIPPED')",
    )
    .execute(pool)
    .await;
    assert_pg_code(bad_attendance, "23514")?;

    let bad_conduct = sqlx::query(
        "INSERT INTO homeroom_records (enrollment_id, worship_conduct) \
         VALUES (gen_random_uuid(), 'E')",
    )
    .execute(pool)
    .await;
    assert_pg_code(bad_conduct, "23514")?;

    let bad_promo = sqlx::query(
        "INSERT INTO homeroom_records (enrollment_id, promotion_status) \
         VALUES (gen_random_uuid(), 'DROPPED')",
    )
    .execute(pool)
    .await;
    assert_pg_code(bad_promo, "23514")?;

    let bad_extra_grade = sqlx::query(
        "INSERT INTO extracurricular_scores (extracurricular_id, enrollment_id, semester_id, grade) \
         VALUES (gen_random_uuid(), gen_random_uuid(), gen_random_uuid(), 'Z')",
    )
    .execute(pool)
    .await;
    assert_pg_code(bad_extra_grade, "23514")
}

async fn assert_cocurricular_and_rdm_checks(pool: &PgPool) -> TestResult {
    let activity_id: String = sqlx::query_scalar(
        "INSERT INTO cocurricular_activities (classroom_id, semester_id, dimension, description, created_by_user_id) \
         VALUES (gen_random_uuid(), gen_random_uuid(), 'Cinta Ilmu', 'Literasi', gen_random_uuid()) \
         RETURNING id::text",
    )
    .fetch_one(pool)
    .await?;

    let bad_level = sqlx::query(
        "INSERT INTO cocurricular_scores (activity_id, enrollment_id, level) \
         VALUES ($1::uuid, gen_random_uuid(), 'XX')",
    )
    .bind(&activity_id)
    .execute(pool)
    .await;
    assert_pg_code(bad_level, "23514")?;

    let bad_sas = sqlx::query("UPDATE rdm_settings SET sas_type = 'OTHER' WHERE id = 1")
        .execute(pool)
        .await;
    assert_pg_code(bad_sas, "23514")?;
    assert_rdm_push_tables_checks(pool).await
}

async fn assert_rdm_push_tables_checks(pool: &PgPool) -> TestResult {
    let has_exam_event_col: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM information_schema.columns \
         WHERE table_schema = 'public' AND table_name = 'assessment_items' AND column_name = 'exam_event_id')",
    )
    .fetch_one(pool)
    .await?;
    assert!(has_exam_event_col);

    let bad_push_status = sqlx::query(
        "INSERT INTO rdm_pushes (teaching_assignment_id, pushed_by_id, status) \
         VALUES (gen_random_uuid(), gen_random_uuid(), 'UNKNOWN')",
    )
    .execute(pool)
    .await;
    assert_pg_code(bad_push_status, "23514")?;

    let bad_push_step = sqlx::query(
        "INSERT INTO rdm_pushes (teaching_assignment_id, pushed_by_id, status, step) \
         VALUES (gen_random_uuid(), gen_random_uuid(), 'FAILED', 'bogus')",
    )
    .execute(pool)
    .await;
    assert_pg_code(bad_push_step, "23514")?;

    sqlx::query(
        "INSERT INTO rdm_accounts (user_id, username, password_ciphertext) \
         VALUES ('22222222-2222-2222-2222-222222222222'::uuid, 'guru1', 'v1.a.b.c')",
    )
    .execute(pool)
    .await?;
    let dup_account = sqlx::query(
        "INSERT INTO rdm_accounts (user_id, username, password_ciphertext) \
         VALUES ('22222222-2222-2222-2222-222222222222'::uuid, 'guru2', 'v1.a.b.c')",
    )
    .execute(pool)
    .await;
    assert_pg_code(dup_account, "23505")
}

async fn assert_attendances_nulls_not_distinct_and_gin_index(pool: &PgPool) -> TestResult {
    let enrollment = "11111111-1111-1111-1111-111111111111";
    sqlx::query(
        "INSERT INTO attendances (enrollment_id, schedule_id, date, status) \
         VALUES ($1::uuid, NULL, '2026-10-01', 'PRESENT')",
    )
    .bind(enrollment)
    .execute(pool)
    .await?;

    let dup_null_schedule = sqlx::query(
        "INSERT INTO attendances (enrollment_id, schedule_id, date, status) \
         VALUES ($1::uuid, NULL, '2026-10-01', 'LATE')",
    )
    .bind(enrollment)
    .execute(pool)
    .await;
    assert_pg_code(dup_null_schedule, "23505")?;

    let has_gin_idx: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_indexes \
         WHERE schemaname = 'public' AND tablename = 'score_submissions' AND indexname = 'score_submissions_rows_idx')",
    )
    .fetch_one(pool)
    .await?;
    assert!(has_gin_idx);

    sqlx::query(
        "INSERT INTO score_submissions (teaching_assignment_id, rows) \
         VALUES (gen_random_uuid(), '[{\"enrollmentId\": \"11111111-1111-1111-1111-111111111111\", \"score\": 92}]'::jsonb)",
    )
    .execute(pool)
    .await?;

    let matched: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM score_submissions \
         WHERE rows @> '[{\"enrollmentId\": \"11111111-1111-1111-1111-111111111111\"}]'::jsonb",
    )
    .fetch_one(pool)
    .await?;
    assert_eq!(matched, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn schema_creates_all_19_tables_seeds_rdm_and_enforces_checks_and_nulls_not_distinct(
    pool: PgPool,
) -> TestResult {
    assert_tables_columns_and_rdm_seed(&pool).await?;
    assert_enum_checks(&pool).await?;
    assert_cocurricular_and_rdm_checks(&pool).await?;
    assert_attendances_nulls_not_distinct_and_gin_index(&pool).await
}

#[sqlx::test(migrations = false)]
async fn migration_0002_backfills_unique_exam_event_ids_and_skips_ambiguous_or_override(
    pool: PgPool,
) -> TestResult {
    let m1 = include_str!("../migrations/0001_create_assessment_schema.sql");
    let m2 = include_str!("../migrations/0002_add_exam_event_and_rdm_push.sql");
    sqlx::raw_sql(m1).execute(&pool).await?;

    let ta = "11111111-1111-1111-1111-111111111111";
    let enr1 = "22222222-2222-2222-2222-222222222221";
    let enr2 = "22222222-2222-2222-2222-222222222222";
    let ev1 = "33333333-3333-3333-3333-333333333331";
    let ev2 = "33333333-3333-3333-3333-333333333332";

    let item_unique: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type) \
         VALUES ($1::uuid, '  ASAS Ganjil ', 'FINAL') RETURNING id",
    )
    .bind(ta)
    .fetch_one(&pool)
    .await?;
    let item_ambiguous: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type) \
         VALUES ($1::uuid, 'ASTS Ganjil', 'MIDTERM') RETURNING id",
    )
    .bind(ta)
    .fetch_one(&pool)
    .await?;
    let item_override: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type, is_final_override) \
         VALUES ($1::uuid, 'ASAS Ganjil', 'FINAL', TRUE) RETURNING id",
    )
    .bind(ta)
    .fetch_one(&pool)
    .await?;

    for (item_id, enr) in [
        (item_unique, enr1),
        (item_ambiguous, enr1),
        (item_ambiguous, enr2),
        (item_override, enr1),
    ] {
        sqlx::query(
            "INSERT INTO student_scores (enrollment_id, assessment_item_id, score) \
             VALUES ($1::uuid, $2, 85)",
        )
        .bind(enr)
        .bind(item_id)
        .execute(&pool)
        .await?;
    }

    for (sess, enr, ev, ev_name, etype) in [
        (
            "44444444-4444-4444-4444-444444444441",
            enr1,
            ev1,
            "asas ganjil",
            "FINAL",
        ),
        (
            "44444444-4444-4444-4444-444444444442",
            enr1,
            ev1,
            "ASTS Ganjil",
            "MIDTERM",
        ),
        (
            "44444444-4444-4444-4444-444444444443",
            enr2,
            ev2,
            "ASTS Ganjil",
            "MIDTERM",
        ),
    ] {
        sqlx::query(
            "INSERT INTO exam_scores (exam_session_id, enrollment_id, student_id, subject_id, grade_id, classroom_id, semester_id, exam_title, event_id, event_name, exam_type, raw_score, max_score, score, graded_at) \
             VALUES ($1::uuid, $2::uuid, gen_random_uuid(), gen_random_uuid(), gen_random_uuid(), gen_random_uuid(), gen_random_uuid(), 'Ujian', $3::uuid, $4, $5, 85, 100, 85, NOW())",
        )
        .bind(sess)
        .bind(enr)
        .bind(ev)
        .bind(ev_name)
        .bind(etype)
        .execute(&pool)
        .await?;
    }

    sqlx::raw_sql(m2).execute(&pool).await?;

    let unique_ev: Option<uuid::Uuid> =
        sqlx::query_scalar("SELECT exam_event_id FROM assessment_items WHERE id = $1")
            .bind(item_unique)
            .fetch_one(&pool)
            .await?;
    let amb_ev: Option<uuid::Uuid> =
        sqlx::query_scalar("SELECT exam_event_id FROM assessment_items WHERE id = $1")
            .bind(item_ambiguous)
            .fetch_one(&pool)
            .await?;
    let ov_ev: Option<uuid::Uuid> =
        sqlx::query_scalar("SELECT exam_event_id FROM assessment_items WHERE id = $1")
            .bind(item_override)
            .fetch_one(&pool)
            .await?;

    assert_eq!(unique_ev, Some(uuid::Uuid::parse_str(ev1)?));
    assert_eq!(amb_ev, None);
    assert_eq!(ov_ev, None);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn health_endpoint_returns_200_and_request_id_header(pool: PgPool) -> TestResult {
    let identity = Arc::new(MockIdentityPort::new());
    let state = build_single_server_state(pool, "http://127.0.0.1:1", identity)?;
    let _ = state.identity_port();
    assert_eq!(state.provisioning_token(), PROVISIONING_TOKEN);

    let app = build_router(state);
    let resp = app
        .oneshot(Request::builder().uri("/health").body(Body::empty())?)
        .await?;
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.headers().contains_key("x-request-id"));

    let body = to_bytes(resp.into_body(), 64 * 1024).await?;
    let json: Value = serde_json::from_slice(&body)?;
    assert_eq!(json["status"], "ok");
    assert_eq!(json["info"]["database"]["status"], "up");

    let doc = build_openapi_document();
    assert_eq!(doc.info.title, "241 Assessment Service API");
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));
    let doc_json = serde_json::to_value(&doc)?;
    assert!(doc_json.pointer("/paths/~1health/get").is_some());
    Ok(())
}
