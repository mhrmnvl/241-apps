use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{CredentialRow, CredentialWithCodeRow};
use crate::modules::credentials::domain::{
    CredentialLookup, CredentialStatus, PresenceSubjectType,
};
use crate::shared::date::jakarta_day_range;

pub(in crate::modules::credentials) const CREDENTIAL_COLUMNS: &str = "id, user_id, subject_type, status, issued_at, issued_by_id, revoked_at, revoked_reason, replaced_by_id, created_at, updated_at";
pub(in crate::modules::credentials) const CREDENTIAL_CODE_COLUMNS: &str = "id, user_id, subject_type, code, status, issued_at, issued_by_id, revoked_at, revoked_reason, replaced_by_id, created_at, updated_at";

const LIST_WHERE: &str = "
    WHERE deleted_at IS NULL
      AND ($1::text IS NULL OR subject_type = $1)
      AND ($2::text IS NULL OR status = $2)
      AND ($3::uuid IS NULL OR user_id = $3)
";

#[derive(FromRow)]
struct LookupRow {
    id: Uuid,
    user_id: Uuid,
    subject_type: String,
    status: String,
}

pub(in crate::modules::credentials) async fn list_filtered(
    pool: &PgPool,
    subject_type: Option<PresenceSubjectType>,
    status: Option<CredentialStatus>,
    user_id: Option<Uuid>,
) -> Result<Vec<CredentialRow>, AppError> {
    let sql = format!(
        "SELECT {CREDENTIAL_COLUMNS} FROM presence_credentials {LIST_WHERE} \
         ORDER BY issued_at DESC, id ASC"
    );
    let rows: Vec<CredentialRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(subject_type.map(PresenceSubjectType::as_str))
        .bind(status.map(CredentialStatus::as_str))
        .bind(user_id)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub(in crate::modules::credentials) async fn list_paged(
    pool: &PgPool,
    subject_type: Option<PresenceSubjectType>,
    status: Option<CredentialStatus>,
    user_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<CredentialRow>, i64), AppError> {
    let count_sql = format!("SELECT COUNT(*) FROM presence_credentials {LIST_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(subject_type.map(PresenceSubjectType::as_str))
        .bind(status.map(CredentialStatus::as_str))
        .bind(user_id)
        .fetch_one(pool)
        .await?;

    let list_sql = format!(
        "SELECT {CREDENTIAL_COLUMNS} FROM presence_credentials {LIST_WHERE} \
         ORDER BY issued_at DESC, id ASC LIMIT $4 OFFSET $5"
    );
    let rows: Vec<CredentialRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(subject_type.map(PresenceSubjectType::as_str))
        .bind(status.map(CredentialStatus::as_str))
        .bind(user_id)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    Ok((rows, total))
}

pub(in crate::modules::credentials) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<CredentialRow>, AppError> {
    let sql = format!(
        "SELECT {CREDENTIAL_COLUMNS} FROM presence_credentials \
         WHERE id = $1 AND deleted_at IS NULL"
    );
    let row: Option<CredentialRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub(in crate::modules::credentials) async fn list_active_for_print(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<CredentialWithCodeRow>, AppError> {
    let sql = format!(
        "SELECT {CREDENTIAL_CODE_COLUMNS} FROM presence_credentials \
         WHERE user_id = ANY($1) AND status = 'ACTIVE' AND deleted_at IS NULL \
         ORDER BY issued_at DESC, id ASC"
    );
    let rows: Vec<CredentialWithCodeRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_ids)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub(in crate::modules::credentials) async fn find_by_code(
    pool: &PgPool,
    code: &str,
) -> Result<Option<CredentialLookup>, AppError> {
    let row: Option<LookupRow> = sqlx::query_as(
        "SELECT id, user_id, subject_type, status \
         FROM presence_credentials \
         WHERE code = $1 AND deleted_at IS NULL \
         LIMIT 1",
    )
    .bind(code)
    .fetch_optional(pool)
    .await?;
    row.map(|found| {
        Ok(CredentialLookup {
            id: found.id,
            user_id: found.user_id,
            subject_type: PresenceSubjectType::parse_db(&found.subject_type)?,
            status: CredentialStatus::parse_db(&found.status)?,
        })
    })
    .transpose()
}

pub(in crate::modules::credentials) async fn find_active_subject_type(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<PresenceSubjectType>, AppError> {
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT subject_type FROM presence_credentials \
         WHERE user_id = $1 AND status = 'ACTIVE' AND deleted_at IS NULL \
         LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    raw.as_deref()
        .map(PresenceSubjectType::parse_db)
        .transpose()
}

pub(in crate::modules::credentials) async fn was_valid_on_date(
    pool: &PgPool,
    user_id: Uuid,
    date: Date,
    tz: &TimeZone,
) -> Result<bool, AppError> {
    let (day_start_utc, day_end_utc) = jakarta_day_range(date, tz);
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
             SELECT 1 FROM presence_credentials
             WHERE user_id = $1
               AND deleted_at IS NULL
               AND issued_at <= $3
               AND (revoked_at IS NULL OR revoked_at >= $2)
         )",
    )
    .bind(user_id)
    .bind(jiff_sqlx::Timestamp::from(day_start_utc))
    .bind(jiff_sqlx::Timestamp::from(day_end_utc))
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(in crate::modules::credentials) async fn list_active_roster_user_ids(
    pool: &PgPool,
    subject_type: PresenceSubjectType,
    user_id_filter: Option<Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT user_id FROM presence_credentials \
         WHERE status = 'ACTIVE' AND deleted_at IS NULL \
           AND subject_type = $1 \
           AND ($2::uuid IS NULL OR user_id = $2) \
         ORDER BY user_id ASC",
    )
    .bind(subject_type.as_str())
    .bind(user_id_filter)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub(in crate::modules::credentials) async fn count_active_holders(
    pool: &PgPool,
    subject_type: PresenceSubjectType,
) -> Result<i64, AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM presence_credentials \
         WHERE status = 'ACTIVE' AND deleted_at IS NULL AND subject_type = $1",
    )
    .bind(subject_type.as_str())
    .fetch_one(pool)
    .await?;
    Ok(total)
}
