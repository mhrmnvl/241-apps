use std::collections::HashMap;

use jiff::Timestamp;
use platform_core::error::{AppError, Refusal};
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

use super::super::dtos_push::{RdmPushStatus, RdmPushStep};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdmAccountRecord {
    pub user_id: Uuid,
    pub username: String,
    pub password_ciphertext: String,
    pub verified_at: Option<Timestamp>,
}

#[derive(sqlx::FromRow)]
struct RdmAccountRow {
    user_id: Uuid,
    username: String,
    password_ciphertext: String,
    verified_at: Option<jiff_sqlx::Timestamp>,
}

impl From<RdmAccountRow> for RdmAccountRecord {
    fn from(row: RdmAccountRow) -> Self {
        Self {
            user_id: row.user_id,
            username: row.username,
            password_ciphertext: row.password_ciphertext,
            verified_at: row.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdmPushRecord {
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub pushed_by_id: Uuid,
    pub batch_id: Option<Uuid>,
    pub status: RdmPushStatus,
    pub step: Option<RdmPushStep>,
    pub refusal: Option<Refusal>,
    pub written: i32,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone)]
pub struct RecordRdmPushInput {
    pub teaching_assignment_id: Uuid,
    pub pushed_by_id: Uuid,
    pub batch_id: Option<Uuid>,
    pub status: RdmPushStatus,
    pub step: Option<RdmPushStep>,
    pub refusal: Option<Refusal>,
    pub written: i32,
}

#[derive(sqlx::FromRow)]
struct RdmPushRow {
    id: Uuid,
    teaching_assignment_id: Uuid,
    pushed_by_id: Uuid,
    batch_id: Option<Uuid>,
    status: String,
    step: Option<String>,
    message: Option<String>,
    refusal: Option<Json<Refusal>>,
    written: i32,
    created_at: jiff_sqlx::Timestamp,
}

impl TryFrom<RdmPushRow> for RdmPushRecord {
    type Error = AppError;

    fn try_from(row: RdmPushRow) -> Result<Self, Self::Error> {
        let status = RdmPushStatus::from_db(&row.status)?;
        let step = row.step.as_deref().map(RdmPushStep::from_db).transpose()?;
        Ok(Self {
            id: row.id,
            teaching_assignment_id: row.teaching_assignment_id,
            pushed_by_id: row.pushed_by_id,
            batch_id: row.batch_id,
            status,
            step,
            refusal: row.refusal.map(|refusal| refusal.0).or_else(|| {
                row.message.map(|message| Refusal {
                    message,
                    ..Refusal::default()
                })
            }),
            written: row.written,
            created_at: row.created_at.to_jiff(),
        })
    }
}

pub async fn find_account_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<RdmAccountRecord>, AppError> {
    let row = sqlx::query_as::<_, RdmAccountRow>(
        "SELECT user_id, username, password_ciphertext, verified_at \
         FROM rdm_accounts WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn find_accounts_by_users(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<HashMap<Uuid, RdmAccountRecord>, AppError> {
    if user_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, RdmAccountRow>(
        "SELECT user_id, username, password_ciphertext, verified_at \
         FROM rdm_accounts WHERE user_id = ANY($1)",
    )
    .bind(user_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.user_id, RdmAccountRecord::from(row)))
        .collect())
}

pub async fn upsert_account(
    pool: &PgPool,
    user_id: Uuid,
    username: &str,
    password_ciphertext: &str,
    verified_at: Timestamp,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO rdm_accounts (user_id, username, password_ciphertext, verified_at, updated_at) \
         VALUES ($1, $2, $3, $4, NOW()) \
         ON CONFLICT (user_id) DO UPDATE SET \
             username = EXCLUDED.username, \
             password_ciphertext = EXCLUDED.password_ciphertext, \
             verified_at = EXCLUDED.verified_at, \
             updated_at = NOW()",
    )
    .bind(user_id)
    .bind(username)
    .bind(password_ciphertext)
    .bind(jiff_sqlx::Timestamp::from(verified_at))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn mark_account_unverified(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE rdm_accounts SET verified_at = NULL, updated_at = NOW() WHERE user_id = $1",
    )
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn record_push(
    pool: &PgPool,
    input: &RecordRdmPushInput,
) -> Result<RdmPushRecord, AppError> {
    let row = sqlx::query_as::<_, RdmPushRow>(
        "INSERT INTO rdm_pushes \
         (teaching_assignment_id, pushed_by_id, batch_id, status, step, refusal, written) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         RETURNING id, teaching_assignment_id, pushed_by_id, batch_id, status, step, message, refusal, written, created_at",
    )
    .bind(input.teaching_assignment_id)
    .bind(input.pushed_by_id)
    .bind(input.batch_id)
    .bind(input.status.as_str())
    .bind(input.step.map(RdmPushStep::as_str))
    .bind(input.refusal.as_ref().map(Json))
    .bind(input.written)
    .fetch_one(pool)
    .await?;
    RdmPushRecord::try_from(row)
}

pub async fn latest_pushes_for(
    pool: &PgPool,
    teaching_assignment_ids: &[Uuid],
) -> Result<HashMap<Uuid, RdmPushRecord>, AppError> {
    if teaching_assignment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, RdmPushRow>(
        "SELECT DISTINCT ON (teaching_assignment_id) \
         id, teaching_assignment_id, pushed_by_id, batch_id, status, step, message, refusal, written, created_at \
         FROM rdm_pushes \
         WHERE teaching_assignment_id = ANY($1) \
         ORDER BY teaching_assignment_id, created_at DESC, id DESC",
    )
    .bind(teaching_assignment_ids)
    .fetch_all(pool)
    .await?;
    let mut out = HashMap::with_capacity(rows.len());
    for row in rows {
        let rec = RdmPushRecord::try_from(row)?;
        out.insert(rec.teaching_assignment_id, rec);
    }
    Ok(out)
}

pub async fn candidate_teaching_assignment_ids(pool: &PgPool) -> Result<Vec<Uuid>, AppError> {
    Ok(sqlx::query_scalar::<_, Uuid>(
        "SELECT DISTINCT teaching_assignment_id FROM assessment_items WHERE deleted_at IS NULL",
    )
    .fetch_all(pool)
    .await?)
}
