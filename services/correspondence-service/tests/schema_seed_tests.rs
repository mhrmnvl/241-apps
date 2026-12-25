use std::collections::HashSet;
use std::time::Duration;

use correspondence_service::config::{
    DEFAULT_LOOKUP_CACHE_TTL, DEFAULT_LOOKUP_TIMEOUT, DEFAULT_PORT, parse_optional_url,
};
use correspondence_service::state::CorrespondenceState;
use platform_core::auth::HasIdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use serde_json::Value;
use sqlx::PgPool;
use sqlx::postgres::PgQueryResult;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXPECTED_TABLES: [&str; 9] = [
    "correspondence_settings",
    "correspondence_signers",
    "letter_categories",
    "letter_sequence_counters",
    "letter_templates",
    "outgoing_letters",
    "incoming_agenda_counters",
    "incoming_letters",
    "letter_dispositions",
];

const EXPECTED_CATEGORY_CODES: [&str; 12] = [
    "SKep", "SKet", "SLeg", "SPOr", "SPem", "SPer", "BOS", "SPny", "SPnS", "SPrm", "STug", "SUnd",
];

fn assert_state_traits<T: HasIdentityPort + HasProvisioningToken + Clone>() {}

fn assert_unique_violation(result: Result<PgQueryResult, sqlx::Error>) -> TestResult {
    match result {
        Err(err) => {
            let code = err
                .as_database_error()
                .and_then(sqlx::error::DatabaseError::code);
            assert_eq!(code.as_deref(), Some("23505"));
            Ok(())
        }
        Ok(_) => Err("expected PostgreSQL unique violation 23505".into()),
    }
}

async fn assert_all_tables_present(pool: &PgPool) -> TestResult {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public'",
    )
    .fetch_all(pool)
    .await?;
    let table_set: HashSet<&str> = tables.iter().map(String::as_str).collect();
    for expected in EXPECTED_TABLES {
        assert!(table_set.contains(expected), "missing table {expected}");
    }
    Ok(())
}

async fn assert_decree_template(pool: &PgPool) -> TestResult {
    let decree: (String, String, bool, Option<String>, Option<String>, Option<Value>) =
        sqlx::query_as(
            "SELECT layout_type, entity_source, has_appendix, appendix_title, appendix_html, decree_sections \
             FROM letter_templates WHERE name = 'SK Pembentukan Panitia / Tim Kerja' AND deleted_at IS NULL",
        )
        .fetch_one(pool)
        .await?;
    assert_eq!(decree.0, "DECREE");
    assert_eq!(decree.1, "EMPLOYEES_MULTI");
    assert!(decree.2);
    assert_eq!(decree.3.as_deref(), Some("SUSUNAN PANITIA KEGIATAN"));
    assert_eq!(decree.4.as_deref(), Some("<p>{{tabel_pegawai}}</p>"));
    let sections = decree.5.ok_or("missing decree_sections JSONB")?;
    assert_eq!(
        sections.get("headerTitle").and_then(Value::as_str),
        Some("SURAT KEPUTUSAN KEPALA MADRASAH")
    );
    let decisions = sections
        .get("decisions")
        .and_then(Value::as_array)
        .ok_or("missing decisions array")?;
    assert_eq!(decisions.len(), 3);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn seeds_default_setting_12_categories_and_4_templates(pool: PgPool) -> TestResult {
    assert_all_tables_present(&pool).await?;

    let setting: (String, String, String, String) = sqlx::query_as(
        "SELECT key, institution_code, default_city, default_number_pattern \
         FROM correspondence_settings WHERE key = 'default'",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(setting.0, "default");
    assert_eq!(setting.1, "PPI-MTs");
    assert_eq!(setting.2, "Bandung");
    assert_eq!(setting.3, "{seq}/{inst}/{code}/{romanMonth}/{year}");

    let categories: Vec<(String, String, i32)> = sqlx::query_as(
        "SELECT code, default_layout, sequence_padding \
         FROM letter_categories WHERE deleted_at IS NULL ORDER BY sort_order ASC",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(categories.len(), 12);
    let codes: Vec<&str> = categories.iter().map(|c| c.0.as_str()).collect();
    assert_eq!(codes, EXPECTED_CATEGORY_CODES);
    assert_eq!(categories[0].1, "DECREE");
    assert_eq!(categories[0].2, 3);

    let total_templates: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM letter_templates WHERE deleted_at IS NULL")
            .fetch_one(&pool)
            .await?;
    let null_decree_templates: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM letter_templates WHERE deleted_at IS NULL AND decree_sections IS NULL",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(total_templates, 4);
    assert_eq!(null_decree_templates, 3);

    assert_decree_template(&pool).await?;
    Ok(())
}

async fn assert_signer_single_default_index(pool: &PgPool) -> TestResult {
    let first_id: Uuid = sqlx::query_scalar(
        "INSERT INTO correspondence_signers (name, title, is_default) \
         VALUES ('Kepala A', 'Kepala Madrasah', true) RETURNING id",
    )
    .fetch_one(pool)
    .await?;

    let dup = sqlx::query(
        "INSERT INTO correspondence_signers (name, title, is_default) \
         VALUES ('Kepala B', 'Kepala Madrasah', true)",
    )
    .execute(pool)
    .await;
    assert_unique_violation(dup)?;

    sqlx::query("UPDATE correspondence_signers SET deleted_at = now() WHERE id = $1")
        .bind(first_id)
        .execute(pool)
        .await?;

    sqlx::query(
        "INSERT INTO correspondence_signers (name, title, is_default) \
         VALUES ('Kepala B', 'Kepala Madrasah', true)",
    )
    .execute(pool)
    .await?;
    Ok(())
}

async fn assert_category_active_code_index(pool: &PgPool) -> TestResult {
    let dup = sqlx::query(
        "INSERT INTO letter_categories (name, code, default_layout) \
         VALUES ('Keputusan Duplikat', 'SKep', 'DECREE')",
    )
    .execute(pool)
    .await;
    assert_unique_violation(dup)?;

    sqlx::query("UPDATE letter_categories SET deleted_at = now() WHERE code = 'SKep'")
        .execute(pool)
        .await?;

    sqlx::query(
        "INSERT INTO letter_categories (name, code, default_layout) \
         VALUES ('Keputusan Baru', 'SKep', 'DECREE')",
    )
    .execute(pool)
    .await?;
    Ok(())
}

async fn assert_outgoing_seq_partial_index(pool: &PgPool) -> TestResult {
    let category_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM letter_categories WHERE code = 'SPem' AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;
    let creator_id = Uuid::new_v4();

    for subject in ["Draft Satu", "Draft Dua"] {
        sqlx::query(
            "INSERT INTO outgoing_letters \
             (category_id, mode, status, layout_type, letter_year, letter_date, city, subject, created_by_id) \
             VALUES ($1, 'COMPOSED', 'DRAFT', 'FORMAL_LETTER', 2026, '2026-08-10', 'Bandung', $2, $3)",
        )
        .bind(category_id)
        .bind(subject)
        .bind(creator_id)
        .execute(pool)
        .await?;
    }

    sqlx::query(
        "INSERT INTO outgoing_letters \
         (category_id, mode, status, layout_type, letter_year, sequence_number, letter_number, letter_date, city, subject, created_by_id) \
         VALUES ($1, 'RESERVED_ONLY', 'RESERVED', 'FORMAL_LETTER', 2026, 1, '001/PPI-MTs/SPem/VIII/2026', '2026-08-10', 'Bandung', '', $2)",
    )
    .bind(category_id)
    .bind(creator_id)
    .execute(pool)
    .await?;

    let dup_seq = sqlx::query(
        "INSERT INTO outgoing_letters \
         (category_id, mode, status, layout_type, letter_year, sequence_number, letter_number, letter_date, city, subject, created_by_id) \
         VALUES ($1, 'RESERVED_ONLY', 'RESERVED', 'FORMAL_LETTER', 2026, 1, '001-DUP/PPI-MTs/SPem/VIII/2026', '2026-08-11', 'Bandung', '', $2)",
    )
    .bind(category_id)
    .bind(creator_id)
    .execute(pool)
    .await;
    assert_unique_violation(dup_seq)?;
    Ok(())
}

async fn assert_incoming_agenda_unique_index(pool: &PgPool) -> TestResult {
    let creator_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO incoming_letters \
         (agenda_year, agenda_number, origin_letter_number, letter_date, received_date, sender_name, subject, created_by_id) \
         VALUES (2026, 1, '001/EXT/2026', '2026-08-09', '2026-08-10', 'Kemenag', 'Edaran 1', $1)",
    )
    .bind(creator_id)
    .execute(pool)
    .await?;

    let dup = sqlx::query(
        "INSERT INTO incoming_letters \
         (agenda_year, agenda_number, origin_letter_number, letter_date, received_date, sender_name, subject, created_by_id) \
         VALUES (2026, 1, '002/EXT/2026', '2026-08-09', '2026-08-10', 'Kemenag', 'Edaran 2', $1)",
    )
    .bind(creator_id)
    .execute(pool)
    .await;
    assert_unique_violation(dup)?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enforces_partial_unique_indexes_for_signer_category_and_outgoing_seq(
    pool: PgPool,
) -> TestResult {
    assert_signer_single_default_index(&pool).await?;
    assert_category_active_code_index(&pool).await?;
    assert_outgoing_seq_partial_index(&pool).await?;
    assert_incoming_agenda_unique_index(&pool).await?;
    Ok(())
}

#[test]
fn config_optional_urls_handle_unset_and_whitespace() {
    assert_state_traits::<CorrespondenceState>();
    assert_eq!(DEFAULT_PORT, 4400);
    assert_eq!(DEFAULT_LOOKUP_TIMEOUT, Duration::from_secs(3));
    assert_eq!(DEFAULT_LOOKUP_CACHE_TTL, Duration::from_mins(1));
    assert_eq!(parse_optional_url(None), None);
    assert_eq!(parse_optional_url(Some("")), None);
    assert_eq!(parse_optional_url(Some("   \t\n ")), None);
    assert_eq!(
        parse_optional_url(Some("https://employee.example.com")),
        Some("https://employee.example.com".to_owned())
    );
    assert_eq!(
        parse_optional_url(Some("  https://academic.example.com/  ")),
        Some("https://academic.example.com/".to_owned())
    );
}
