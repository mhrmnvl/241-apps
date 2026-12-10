use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::{ActivityStatus, ExamActivity};
use crate::shared::policy::ExamPolicy;

use super::{ACTIVITY_COLS, ActivityRow, write_audit_tx};

pub(crate) async fn update_status(
    pool: &PgPool,
    id: Uuid,
    status: ActivityStatus,
    actor_id: Uuid,
) -> Result<Option<(ActivityStatus, ExamActivity)>, ExamError> {
    let mut tx = pool.begin().await?;
    let lock_sql = format!("SELECT {ACTIVITY_COLS} FROM exam_activities WHERE id = $1 FOR UPDATE");
    let Some(before_row) = sqlx::query_as::<_, ActivityRow>(&lock_sql)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
    else {
        return Ok(None);
    };
    let before = before_row.into_entity()?;
    let upd_sql = format!(
        "UPDATE exam_activities SET status = $2, updated_at = NOW()
         WHERE id = $1 RETURNING {ACTIVITY_COLS}"
    );
    let updated = sqlx::query_as::<_, ActivityRow>(&upd_sql)
        .bind(id)
        .bind(status.as_str())
        .fetch_one(&mut *tx)
        .await?
        .into_entity()?;
    write_audit_tx(
        &mut tx,
        id,
        actor_id,
        "UPDATE_STATUS",
        Some(json!({ "status": before.status })),
        Some(json!({ "status": updated.status })),
    )
    .await?;
    tx.commit().await?;
    Ok(Some((before.status, updated)))
}

pub(crate) async fn update_auto_status(
    pool: &PgPool,
    id: Uuid,
    auto_status: bool,
    actor_id: Uuid,
) -> Result<Option<ExamActivity>, ExamError> {
    let mut tx = pool.begin().await?;
    let lock_sql = format!("SELECT {ACTIVITY_COLS} FROM exam_activities WHERE id = $1 FOR UPDATE");
    let Some(before_row) = sqlx::query_as::<_, ActivityRow>(&lock_sql)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
    else {
        return Ok(None);
    };
    let before_flag = before_row.auto_status;
    let upd_sql = format!(
        "UPDATE exam_activities SET auto_status = $2, updated_at = NOW()
         WHERE id = $1 RETURNING {ACTIVITY_COLS}"
    );
    let updated = sqlx::query_as::<_, ActivityRow>(&upd_sql)
        .bind(id)
        .bind(auto_status)
        .fetch_one(&mut *tx)
        .await?
        .into_entity()?;
    write_audit_tx(
        &mut tx,
        id,
        actor_id,
        "UPDATE_AUTO_STATUS",
        Some(json!({ "autoStatus": before_flag })),
        Some(json!({ "autoStatus": updated.auto_status })),
    )
    .await?;
    tx.commit().await?;
    Ok(Some(updated))
}

pub(crate) async fn update_policy(
    pool: &PgPool,
    id: Uuid,
    policy: ExamPolicy,
    actor_id: Uuid,
) -> Result<Option<ExamActivity>, ExamError> {
    let policy_json =
        serde_json::to_value(policy).map_err(|e| ExamError::internal(e.to_string()))?;
    let mut tx = pool.begin().await?;
    let lock_sql = format!("SELECT {ACTIVITY_COLS} FROM exam_activities WHERE id = $1 FOR UPDATE");
    let Some(before_row) = sqlx::query_as::<_, ActivityRow>(&lock_sql)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
    else {
        return Ok(None);
    };
    if before_row.status == ActivityStatus::Active.as_str() {
        return Err(ExamError::conflict(
            "ACTIVITY_ACTIVE",
            "Kebijakan kegiatan yang sedang berjalan tidak boleh diubah",
        ));
    }
    let before_policy = before_row.policy;
    let upd_sql = format!(
        "UPDATE exam_activities SET policy = $2, updated_at = NOW()
         WHERE id = $1 RETURNING {ACTIVITY_COLS}"
    );
    let updated = sqlx::query_as::<_, ActivityRow>(&upd_sql)
        .bind(id)
        .bind(&policy_json)
        .fetch_one(&mut *tx)
        .await?
        .into_entity()?;
    write_audit_tx(
        &mut tx,
        id,
        actor_id,
        "UPDATE_POLICY",
        Some(before_policy),
        Some(policy_json),
    )
    .await?;
    tx.commit().await?;
    Ok(Some(updated))
}

pub(crate) async fn rotate_token(
    pool: &PgPool,
    id: Uuid,
    actor_id: Uuid,
) -> Result<Option<ExamActivity>, ExamError> {
    let mut tx = pool.begin().await?;
    let lock_sql = format!("SELECT {ACTIVITY_COLS} FROM exam_activities WHERE id = $1 FOR UPDATE");
    let Some(before_row) = sqlx::query_as::<_, ActivityRow>(&lock_sql)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
    else {
        return Ok(None);
    };
    let previous_rotation = before_row.token_rotation;
    let upd_sql = format!(
        "UPDATE exam_activities SET token_rotation = token_rotation + 1, updated_at = NOW()
         WHERE id = $1 RETURNING {ACTIVITY_COLS}"
    );
    let updated = sqlx::query_as::<_, ActivityRow>(&upd_sql)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?
        .into_entity()?;
    write_audit_tx(
        &mut tx,
        id,
        actor_id,
        "ROTATE_TOKEN",
        Some(json!({ "tokenRotation": previous_rotation })),
        Some(json!({ "tokenRotation": updated.token_rotation })),
    )
    .await?;
    tx.commit().await?;
    Ok(Some(updated))
}
