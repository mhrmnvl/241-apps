use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::modules::exam_sessions::domain::{
    ExamClient, ExamSession, ExamSessionStatus, session_status_str,
};

use super::{SESSION_COLS, SessionRow};

#[derive(Debug, Clone, Default)]
pub(crate) enum PatchNullable<T> {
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
pub(crate) struct SessionPatch {
    pub device_id: PatchNullable<String>,
    pub status: Option<ExamSessionStatus>,
    pub submitted_at: PatchNullable<Timestamp>,
    pub graded_at: PatchNullable<Timestamp>,
    pub raw_score: PatchNullable<f64>,
    pub max_score: PatchNullable<f64>,
    pub released_at: PatchNullable<Timestamp>,
    pub released_by_id: PatchNullable<Uuid>,
    pub violation_count: Option<i32>,
    pub last_seen_at: PatchNullable<Timestamp>,
    pub absent_since: PatchNullable<Timestamp>,
    pub requires_token_reentry: Option<bool>,
    pub locked_by_violation: Option<bool>,
    pub client: Option<ExamClient>,
    pub extra_minutes: Option<i32>,
    pub shuffle_seed: Option<String>,
    pub started_at: Option<Timestamp>,
    pub deadline: Option<Timestamp>,
    pub finalize_at: Option<Timestamp>,
    pub synced_answer_count: Option<i32>,
    pub unsynced_count: Option<i32>,
}

pub(crate) async fn lock_session_tx(
    conn: &mut PgConnection,
    session_id: Uuid,
) -> Result<Option<ExamSession>, AppError> {
    let sql = format!("SELECT {SESSION_COLS} FROM exam_sessions WHERE id = $1 FOR UPDATE");
    let row: Option<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(session_id)
        .fetch_optional(conn)
        .await?;
    row.map(TryInto::try_into).transpose()
}

pub(crate) async fn update_session_with_patch(
    conn: &mut PgConnection,
    cur: &ExamSession,
    p: &SessionPatch,
) -> Result<ExamSession, AppError> {
    let sql = format!(
        "UPDATE exam_sessions
         SET device_id = $2, status = $3, submitted_at = $4, graded_at = $5,
             raw_score = $6, max_score = $7, released_at = $8, released_by_id = $9,
             violation_count = $10, last_seen_at = $11, absent_since = $12,
             requires_token_reentry = $13, locked_by_violation = $14, client = $15,
             extra_minutes = $16, shuffle_seed = $17, started_at = $18, deadline = $19,
             finalize_at = $20, synced_answer_count = $21, unsynced_count = $22,
             updated_at = now()
         WHERE id = $1
         RETURNING {SESSION_COLS}"
    );
    let row: SessionRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(cur.id)
        .bind(p.device_id.resolve(cur.device_id.clone()))
        .bind(session_status_str(p.status.unwrap_or(cur.status)))
        .bind((p.submitted_at.resolve(cur.submitted_at)).map(jiff_sqlx::Timestamp::from))
        .bind((p.graded_at.resolve(cur.graded_at)).map(jiff_sqlx::Timestamp::from))
        .bind(p.raw_score.resolve(cur.raw_score))
        .bind(p.max_score.resolve(cur.max_score))
        .bind((p.released_at.resolve(cur.released_at)).map(jiff_sqlx::Timestamp::from))
        .bind(p.released_by_id.resolve(cur.released_by_id))
        .bind(p.violation_count.unwrap_or(cur.violation_count))
        .bind((p.last_seen_at.resolve(cur.last_seen_at)).map(jiff_sqlx::Timestamp::from))
        .bind((p.absent_since.resolve(cur.absent_since)).map(jiff_sqlx::Timestamp::from))
        .bind(
            p.requires_token_reentry
                .unwrap_or(cur.requires_token_reentry),
        )
        .bind(p.locked_by_violation.unwrap_or(cur.locked_by_violation))
        .bind(p.client.unwrap_or(cur.client).as_str())
        .bind(p.extra_minutes.unwrap_or(cur.extra_minutes))
        .bind(p.shuffle_seed.as_deref().unwrap_or(&cur.shuffle_seed))
        .bind(jiff_sqlx::Timestamp::from(
            p.started_at.unwrap_or(cur.started_at),
        ))
        .bind(jiff_sqlx::Timestamp::from(
            p.deadline.unwrap_or(cur.deadline),
        ))
        .bind(jiff_sqlx::Timestamp::from(
            p.finalize_at.unwrap_or(cur.finalize_at),
        ))
        .bind(p.synced_answer_count.unwrap_or(cur.synced_answer_count))
        .bind(p.unsynced_count.unwrap_or(cur.unsynced_count))
        .fetch_one(conn)
        .await?;
    row.try_into()
}
