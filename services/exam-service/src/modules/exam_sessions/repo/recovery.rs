use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::{
    ExamClient, ExamSession, ExamSessionStatus, SessionAuditAction, session_status_str,
};

use super::{SESSION_COLS, SessionAuditInsert, SessionRow, insert_session_audit_tx};

#[derive(Debug, Clone, Default)]
pub enum PatchNullable<T> {
    #[default]
    Keep,
    Clear,
    Set(T),
}

impl<T: Clone> PatchNullable<T> {
    fn resolve(&self, current: Option<T>) -> Option<T> {
        match self {
            Self::Keep => current,
            Self::Clear => None,
            Self::Set(val) => Some(val.clone()),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SessionPatch {
    pub device_id: PatchNullable<String>,
    pub status: Option<ExamSessionStatus>,
    pub submitted_at: PatchNullable<DateTime<Utc>>,
    pub graded_at: PatchNullable<DateTime<Utc>>,
    pub raw_score: PatchNullable<f64>,
    pub max_score: PatchNullable<f64>,
    pub released_at: PatchNullable<DateTime<Utc>>,
    pub released_by_id: PatchNullable<Uuid>,
    pub violation_count: Option<i32>,
    pub last_seen_at: PatchNullable<DateTime<Utc>>,
    pub absent_since: PatchNullable<DateTime<Utc>>,
    pub requires_token_reentry: Option<bool>,
    pub locked_by_violation: Option<bool>,
    pub client: Option<ExamClient>,
    pub extra_minutes: Option<i32>,
    pub shuffle_seed: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub deadline: Option<DateTime<Utc>>,
    pub finalize_at: Option<DateTime<Utc>>,
    pub synced_answer_count: Option<i32>,
    pub unsynced_count: Option<i32>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RecoveryEffects {
    pub delete_answers: bool,
    pub clear_answer_scores: bool,
    pub delete_publication: bool,
}

pub struct RecoveryAuditEntry {
    pub action: SessionAuditAction,
    pub actor_id: Uuid,
    pub reason: String,
    pub metadata: Value,
}

async fn update_session_with_patch(
    conn: &mut PgConnection,
    cur: &ExamSession,
    p: &SessionPatch,
) -> Result<SessionRow, ExamError> {
    let sql = format!(
        "UPDATE exam_sessions
         SET device_id = $2, status = $3, submitted_at = $4, graded_at = $5,
             raw_score = $6, max_score = $7, released_at = $8, released_by_id = $9,
             violation_count = $10, last_seen_at = $11, absent_since = $12,
             requires_token_reentry = $13, locked_by_violation = $14, client = $15,
             extra_minutes = $16, shuffle_seed = $17, started_at = $18, deadline = $19,
             finalize_at = $20, synced_answer_count = $21, unsynced_count = $22,
             updated_at = NOW()
         WHERE id = $1
         RETURNING {SESSION_COLS}"
    );
    let row: SessionRow = sqlx::query_as(&sql)
        .bind(cur.id)
        .bind(p.device_id.resolve(cur.device_id.clone()))
        .bind(session_status_str(p.status.unwrap_or(cur.status)))
        .bind(p.submitted_at.resolve(cur.submitted_at))
        .bind(p.graded_at.resolve(cur.graded_at))
        .bind(p.raw_score.resolve(cur.raw_score))
        .bind(p.max_score.resolve(cur.max_score))
        .bind(p.released_at.resolve(cur.released_at))
        .bind(p.released_by_id.resolve(cur.released_by_id))
        .bind(p.violation_count.unwrap_or(cur.violation_count))
        .bind(p.last_seen_at.resolve(cur.last_seen_at))
        .bind(p.absent_since.resolve(cur.absent_since))
        .bind(
            p.requires_token_reentry
                .unwrap_or(cur.requires_token_reentry),
        )
        .bind(p.locked_by_violation.unwrap_or(cur.locked_by_violation))
        .bind(p.client.unwrap_or(cur.client).as_str())
        .bind(p.extra_minutes.unwrap_or(cur.extra_minutes))
        .bind(p.shuffle_seed.as_deref().unwrap_or(&cur.shuffle_seed))
        .bind(p.started_at.unwrap_or(cur.started_at))
        .bind(p.deadline.unwrap_or(cur.deadline))
        .bind(p.finalize_at.unwrap_or(cur.finalize_at))
        .bind(p.synced_answer_count.unwrap_or(cur.synced_answer_count))
        .bind(p.unsynced_count.unwrap_or(cur.unsynced_count))
        .fetch_one(conn)
        .await?;
    Ok(row)
}

async fn apply_effects_tx(
    conn: &mut PgConnection,
    session_id: Uuid,
    effects: RecoveryEffects,
) -> Result<(), ExamError> {
    if effects.delete_answers {
        sqlx::query("DELETE FROM exam_answers WHERE session_id = $1")
            .bind(session_id)
            .execute(&mut *conn)
            .await?;
    }
    if effects.clear_answer_scores {
        sqlx::query(
            "UPDATE exam_answers SET score = NULL, updated_at = NOW()
             WHERE session_id = $1 AND graded_by_id IS NULL",
        )
        .bind(session_id)
        .execute(&mut *conn)
        .await?;
    }
    if effects.delete_publication {
        sqlx::query("DELETE FROM score_publications WHERE session_id = $1")
            .bind(session_id)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

pub async fn patch_session(
    pool: &PgPool,
    session_id: Uuid,
    patch: &SessionPatch,
) -> Result<Option<ExamSession>, ExamError> {
    let mut tx = pool.begin().await?;
    let sql = format!("SELECT {SESSION_COLS} FROM exam_sessions WHERE id = $1 FOR UPDATE");
    let row: Option<SessionRow> = sqlx::query_as(&sql)
        .bind(session_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let current: ExamSession = row.try_into()?;
    let updated = update_session_with_patch(&mut tx, &current, patch).await?;
    tx.commit().await?;
    Ok(Some(updated.try_into()?))
}

pub async fn recover_one_atomic<F>(
    pool: &PgPool,
    session_id: Uuid,
    build: F,
    audit: &RecoveryAuditEntry,
    effects: RecoveryEffects,
) -> Result<Option<ExamSession>, ExamError>
where
    F: FnOnce(&ExamSession) -> Result<SessionPatch, ExamError>,
{
    let mut tx = pool.begin().await?;
    let sql = format!("SELECT {SESSION_COLS} FROM exam_sessions WHERE id = $1 FOR UPDATE");
    let row: Option<SessionRow> = sqlx::query_as(&sql)
        .bind(session_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let current: ExamSession = row.try_into()?;
    let patch = build(&current)?;
    let updated_row = update_session_with_patch(&mut tx, &current, &patch).await?;
    apply_effects_tx(&mut tx, session_id, effects).await?;
    let updated: ExamSession = updated_row.try_into()?;
    insert_session_audit_tx(
        &mut tx,
        &SessionAuditInsert {
            session_id: updated.id,
            room_id: updated.room_id,
            schedule_id: updated.schedule_id,
            action: audit.action.as_str(),
            actor_id: audit.actor_id,
            reason: &audit.reason,
            metadata: &audit.metadata,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Some(updated))
}
