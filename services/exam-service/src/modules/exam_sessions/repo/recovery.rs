use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::modules::exam_sessions::domain::{ExamSession, SessionAuditAction};

pub(crate) use super::session_patch::{PatchNullable, SessionPatch};
use super::session_patch::{lock_session_tx, update_session_with_patch};
use super::{SessionAuditInsert, insert_session_audit_tx};

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RecoveryEffects {
    pub delete_answers: bool,
    pub clear_answer_scores: bool,
    pub delete_publication: bool,
}

pub(crate) struct RecoveryAuditHeader {
    pub action: SessionAuditAction,
    pub actor_id: Uuid,
    pub reason: String,
}

pub(crate) struct RecoveryBuild {
    pub patch: SessionPatch,
    pub metadata: Value,
}

async fn apply_effects_tx(
    conn: &mut PgConnection,
    session_id: Uuid,
    effects: RecoveryEffects,
) -> Result<(), AppError> {
    if effects.delete_answers {
        sqlx::query("DELETE FROM exam_answers WHERE session_id = $1")
            .bind(session_id)
            .execute(&mut *conn)
            .await?;
    }
    if effects.clear_answer_scores {
        sqlx::query(
            "UPDATE exam_answers SET score = NULL, updated_at = now()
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

pub(crate) async fn recover_one_atomic<F>(
    pool: &PgPool,
    session_id: Uuid,
    build: F,
    audit: &RecoveryAuditHeader,
    effects: RecoveryEffects,
) -> Result<Option<(ExamSession, Value)>, AppError>
where
    F: FnOnce(&ExamSession, i64) -> Result<RecoveryBuild, AppError>,
{
    let mut tx = pool.begin().await?;
    let Some(current) = lock_session_tx(&mut tx, session_id).await? else {
        return Ok(None);
    };
    let answer_count = if effects.delete_answers {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM exam_answers WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&mut *tx)
            .await?
    } else {
        0
    };
    let plan = build(&current, answer_count)?;
    let updated = update_session_with_patch(&mut tx, &current, &plan.patch).await?;
    apply_effects_tx(&mut tx, session_id, effects).await?;
    insert_session_audit_tx(
        &mut tx,
        &SessionAuditInsert {
            session_id: updated.id,
            room_id: updated.room_id,
            schedule_id: updated.schedule_id,
            action: audit.action.as_str(),
            actor_id: audit.actor_id,
            reason: &audit.reason,
            metadata: &plan.metadata,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Some((updated, plan.metadata)))
}
