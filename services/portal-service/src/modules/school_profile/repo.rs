use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::SchoolProfileRecord;
use crate::shared::visibility::advisory_lock_key;

const DEFAULT_PROFILE_KEY: &str = "default";

#[derive(FromRow)]
struct SchoolProfileDbRow {
    id: Uuid,
    published: Option<Value>,
    draft: Option<Value>,
    published_at: Option<jiff_sqlx::Timestamp>,
    draft_updated_at: Option<jiff_sqlx::Timestamp>,
}

impl SchoolProfileDbRow {
    fn into_record(self) -> SchoolProfileRecord {
        SchoolProfileRecord {
            id: self.id,
            published: self.published,
            draft: self.draft,
            published_at: self.published_at.map(jiff_sqlx::Timestamp::to_jiff),
            draft_updated_at: self.draft_updated_at.map(jiff_sqlx::Timestamp::to_jiff),
        }
    }
}

pub(crate) async fn find_default_profile(
    pool: &PgPool,
) -> Result<Option<SchoolProfileRecord>, AppError> {
    let row: Option<SchoolProfileDbRow> = sqlx::query_as(
        "SELECT id, published, draft, published_at, draft_updated_at
         FROM portal_school_profiles
         WHERE key = $1",
    )
    .bind(DEFAULT_PROFILE_KEY)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(SchoolProfileDbRow::into_record))
}

pub(crate) async fn acquire_profile_lock_tx(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<(), AppError> {
    let lock_key = advisory_lock_key("school_profile", DEFAULT_PROFILE_KEY);
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(lock_key)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn lock_default_profile_tx(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<Option<SchoolProfileRecord>, AppError> {
    let row: Option<SchoolProfileDbRow> = sqlx::query_as(
        "SELECT id, published, draft, published_at, draft_updated_at
         FROM portal_school_profiles
         WHERE key = $1
         FOR UPDATE",
    )
    .bind(DEFAULT_PROFILE_KEY)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.map(SchoolProfileDbRow::into_record))
}

pub(crate) async fn upsert_draft_tx(
    tx: &mut Transaction<'_, Postgres>,
    draft: &Value,
    actor_id: Uuid,
    now: Timestamp,
) -> Result<SchoolProfileRecord, AppError> {
    let row: SchoolProfileDbRow = sqlx::query_as(
        "INSERT INTO portal_school_profiles
         (key, draft, draft_updated_at, draft_updated_by_id, updated_at)
         VALUES ($1, $2, $3, $4, $3)
         ON CONFLICT (key) DO UPDATE SET
           draft = EXCLUDED.draft,
           draft_updated_at = EXCLUDED.draft_updated_at,
           draft_updated_by_id = EXCLUDED.draft_updated_by_id,
           updated_at = EXCLUDED.updated_at
         RETURNING id, published, draft, published_at, draft_updated_at",
    )
    .bind(DEFAULT_PROFILE_KEY)
    .bind(draft)
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(actor_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(row.into_record())
}

pub(crate) async fn publish_profile_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    published: &Value,
    actor_id: Uuid,
    now: Timestamp,
) -> Result<SchoolProfileRecord, AppError> {
    let row: SchoolProfileDbRow = sqlx::query_as(
        "UPDATE portal_school_profiles
         SET published = $2,
             published_at = $3,
             published_by_id = $4,
             draft = NULL,
             draft_updated_at = NULL,
             draft_updated_by_id = NULL,
             updated_at = $3
         WHERE id = $1
         RETURNING id, published, draft, published_at, draft_updated_at",
    )
    .bind(id)
    .bind(published)
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(actor_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(row.into_record())
}

pub(crate) async fn discard_draft_tx(
    tx: &mut Transaction<'_, Postgres>,
    now: Timestamp,
) -> Result<Option<SchoolProfileRecord>, AppError> {
    let row: Option<SchoolProfileDbRow> = sqlx::query_as(
        "UPDATE portal_school_profiles
         SET draft = NULL,
             draft_updated_at = NULL,
             draft_updated_by_id = NULL,
             updated_at = $2
         WHERE key = $1
         RETURNING id, published, draft, published_at, draft_updated_at",
    )
    .bind(DEFAULT_PROFILE_KEY)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.map(SchoolProfileDbRow::into_record))
}
