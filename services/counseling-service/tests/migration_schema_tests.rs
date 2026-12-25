use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use counseling_service::app::build_router;
use counseling_service::platform::academic_lookup::HttpAcademicLookup;
use counseling_service::platform::employee_lookup::HttpEmployeeLookup;
use counseling_service::platform::profile_lookup::HttpProfileLookup;
use counseling_service::platform::student_lookup::HttpStudentLookup;
use counseling_service::state::CounselingState;
use jiff::tz::TimeZone;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::provisioning::HasProvisioningToken;
use platform_core::service_client::ServiceClient;
use platform_core::storage::{HttpS3Storage, S3StorageConfig};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXPECTED_TABLES: [&str; 16] = [
    "counseling_attachments",
    "counseling_sequence_counters",
    "ethics_rules",
    "student_incidents",
    "incident_evidences",
    "counseling_cases",
    "counseling_case_incidents",
    "counseling_sessions",
    "counseling_letter_settings",
    "counseling_signers",
    "student_activities",
    "activity_documents",
    "counseling_letters",
    "counseling_letter_subjects",
    "counseling_letter_attachments",
    "student_gate_passes",
];

fn test_s3_config() -> S3StorageConfig {
    S3StorageConfig {
        endpoint: "http://127.0.0.1:9000".to_owned(),
        region: "us-east-1".to_owned(),
        bucket: "counseling".to_owned(),
        access_key_id: "ak".to_owned(),
        secret_access_key: "sk".to_owned(),
    }
}

fn build_test_state(pool: PgPool) -> Result<CounselingState, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(
        http.clone(),
        "prov-token".to_owned(),
        Duration::from_secs(3),
    );
    Ok(CounselingState {
        pool,
        tz: TimeZone::get("Asia/Jakarta")?,
        provisioning_token: "prov-token".to_owned(),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            "http://127.0.0.1:3000",
            "prov-token".to_owned(),
            IdentityCacheConfig::default(),
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            "http://127.0.0.1:3000",
            "prov-token".to_owned(),
            Duration::from_secs(3),
        )),
        storage: Arc::new(HttpS3Storage::new(
            http,
            test_s3_config(),
            Duration::from_secs(3),
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(
            client.clone(),
            "http://127.0.0.1:3900".to_owned(),
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            client.clone(),
            "http://127.0.0.1:3200".to_owned(),
        )),
        employee_lookup: Arc::new(HttpEmployeeLookup::new(
            client.clone(),
            "http://127.0.0.1:3800".to_owned(),
        )),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            client,
            "http://127.0.0.1:3000".to_owned(),
            Duration::from_secs(60),
        )),
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn all_16_tables_and_default_letter_settings_exist(pool: PgPool) -> TestResult {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public'",
    )
    .fetch_all(&pool)
    .await?;
    let table_set: HashSet<&str> = tables.iter().map(String::as_str).collect();
    for expected in EXPECTED_TABLES {
        assert!(table_set.contains(expected), "missing table {expected}");
    }

    let row: (String, String, String, String, String, String, String) = sqlx::query_as(
        "SELECT key, institution_code, academic_year_code, number_pattern, default_city, institution_title, closing_motto_arabic FROM counseling_letter_settings WHERE key = 'default'",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(row.0, "default");
    assert_eq!(row.1, "MTs-241");
    assert_eq!(row.2, "26.27");
    assert_eq!(row.3, "{seq}/{inst}/{code}/{romanMonth}/{year}");
    assert_eq!(row.4, "Bandung");
    assert_ne!(row.5.trim(), "");
    assert_ne!(row.6.trim(), "");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn ethics_and_activity_checks_enforced(pool: PgPool) -> TestResult {
    sqlx::query(
        "INSERT INTO ethics_rules (code, article, title, description, severity, points) VALUES ('ET-01', 'Pasal 1', 'Terlambat', 'Keterlambatan apel pagi', 'LIGHT', 5)",
    )
    .execute(&pool)
    .await?;
    let dup = sqlx::query(
        "INSERT INTO ethics_rules (code, article, title, description, severity, points) VALUES ('ET-01', 'Pasal 1', 'Duplikat', 'Duplikat aktif', 'LIGHT', 5)",
    )
    .execute(&pool)
    .await;
    assert!(dup.is_err());

    let neg = sqlx::query(
        "INSERT INTO ethics_rules (code, article, title, description, severity, points) VALUES ('ET-02', 'Pasal 2', 'Negatif', 'Poin negatif', 'LIGHT', -1)",
    )
    .execute(&pool)
    .await;
    assert!(neg.is_err());

    let bad_dates = sqlx::query(
        "INSERT INTO student_activities (title, category, start_date, end_date, created_by_user_id) VALUES ('LDKS', 'LDKS', '2026-08-10', '2026-08-09', $1)",
    )
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await;
    assert!(bad_dates.is_err());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn signer_gate_pass_and_warning_checks_enforced(pool: PgPool) -> TestResult {
    let bad_warning = sqlx::query(
        "INSERT INTO counseling_letters (letter_type, warning_level, letter_year, letter_date, city, subject, subject_kind, body_text, created_by_user_id) VALUES ('WARNING_LETTER', 4, 2026, '2026-08-10', 'Bandung', 'SP 4', 'STUDENT', 'Isi', $1)",
    )
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await;
    assert!(bad_warning.is_err());

    sqlx::query(
        "INSERT INTO counseling_signers (name, title, role_slot, is_default) VALUES ('Kepala A', 'Kepala Madrasah', 'PRINCIPAL', TRUE)",
    )
    .execute(&pool)
    .await?;
    let dup_signer = sqlx::query(
        "INSERT INTO counseling_signers (name, title, role_slot, is_default) VALUES ('Kepala B', 'Kepala Madrasah', 'PRINCIPAL', TRUE)",
    )
    .execute(&pool)
    .await;
    assert!(dup_signer.is_err());

    let bad_pass = sqlx::query(
        "INSERT INTO student_gate_passes (pass_number, student_id, student_user_id, student_name_snapshot, pass_date, direction, reason_category, reason, departure_time, approved_by_user_id) VALUES ('IZ-2026-0001', $1, $2, 'Ahmad', '2026-08-10', 'LATE_ENTRY', 'OTHER', 'Telat', '07:15', $3)",
    )
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await;
    assert!(bad_pass.is_err());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn letter_number_partial_unique_enforced(pool: PgPool) -> TestResult {
    let uid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO counseling_letters (letter_type, letter_year, sequence_number, letter_number, letter_date, city, subject, subject_kind, body_text, created_by_user_id) VALUES ('WARNING_LETTER', 2026, 1, '001/MTs-241/SP/VIII/2026', '2026-08-10', 'Bandung', 'SP 1', 'STUDENT', 'Isi', $1)",
    )
    .bind(uid)
    .execute(&pool)
    .await?;

    let dup_seq = sqlx::query(
        "INSERT INTO counseling_letters (letter_type, letter_year, sequence_number, letter_number, letter_date, city, subject, subject_kind, body_text, created_by_user_id) VALUES ('WARNING_LETTER', 2026, 1, '001-DUP', '2026-08-11', 'Bandung', 'SP 1', 'STUDENT', 'Isi', $1)",
    )
    .bind(uid)
    .execute(&pool)
    .await;
    assert!(dup_seq.is_err());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn deleting_incident_evidence_sets_letter_attachment_source_null(pool: PgPool) -> TestResult {
    let uid = Uuid::new_v4();
    let att_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_attachments (owner_module, storage_key, original_name, mime_type, size_bytes, sha256, uploaded_by_user_id) VALUES ('INCIDENT', 'counseling/test.png', 'test.png', 'image/png', 128, $1, $2) RETURNING id",
    )
    .bind("a".repeat(64))
    .bind(uid)
    .fetch_one(&pool)
    .await?;
    let inc_id: Uuid = sqlx::query_scalar(
        "INSERT INTO student_incidents (kind, student_id, student_user_id, student_name_snapshot, occurred_on, severity, summary, reported_by_user_id, recorded_by_user_id) VALUES ('VIOLATION', $1, $2, 'Ahmad', '2026-08-10', 'LIGHT', 'Test', $3, $3) RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(uid)
    .fetch_one(&pool)
    .await?;
    let ev_id: Uuid = sqlx::query_scalar(
        "INSERT INTO incident_evidences (incident_id, attachment_id) VALUES ($1, $2) RETURNING id",
    )
    .bind(inc_id)
    .bind(att_id)
    .fetch_one(&pool)
    .await?;
    let letter_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_letters (letter_type, letter_year, letter_date, city, subject, subject_kind, body_text, created_by_user_id) VALUES ('PARENT_SUMMONS', 2026, '2026-08-10', 'Bandung', 'Panggilan', 'STUDENT', 'Isi', $1) RETURNING id",
    )
    .bind(uid)
    .fetch_one(&pool)
    .await?;
    let la_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_letter_attachments (letter_id, attachment_id, source_incident_evidence_id, label) VALUES ($1, $2, $3, 'Bukti') RETURNING id",
    )
    .bind(letter_id)
    .bind(att_id)
    .bind(ev_id)
    .fetch_one(&pool)
    .await?;

    sqlx::query("DELETE FROM incident_evidences WHERE id = $1")
        .bind(ev_id)
        .execute(&pool)
        .await?;
    let linked: Option<Uuid> = sqlx::query_scalar(
        "SELECT source_incident_evidence_id FROM counseling_letter_attachments WHERE id = $1",
    )
    .bind(la_id)
    .fetch_one(&pool)
    .await?;
    assert!(linked.is_none());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn health_route_and_state_traits_work(pool: PgPool) -> TestResult {
    let state = build_test_state(pool)?;
    assert_eq!(state.provisioning_token(), "prov-token");
    let _identity = state.identity_port();

    let response = build_router(state)
        .oneshot(Request::get("/health").body(Body::empty())?)
        .await?;
    assert_eq!(response.status(), StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn migrate_cli_succeeds_with_only_database_url(pool: PgPool) -> TestResult {
    let base_url = std::env::var("DATABASE_URL")?;
    let db_name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await?;
    let prefix = base_url
        .rsplit_once('/')
        .map(|(head, _)| head)
        .ok_or("invalid DATABASE_URL")?;
    let isolated_url = format!("{prefix}/{db_name}");

    let status = std::process::Command::new(env!("CARGO_BIN_EXE_counseling-service"))
        .env_clear()
        .env("DATABASE_URL", isolated_url)
        .arg("--migrate")
        .status()?;
    assert!(
        status.success(),
        "--migrate should not require upstream service or S3 URLs"
    );
    Ok(())
}
