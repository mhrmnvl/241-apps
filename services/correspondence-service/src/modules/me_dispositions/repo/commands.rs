use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

use crate::modules::incoming::domain::DispositionStatus;
use crate::modules::me_dispositions::domain::MyDisposition;
use crate::modules::me_dispositions::repo::{JOINED_COLS, map_my_disposition};

pub(in crate::modules::me_dispositions) async fn lock_mine_state_for_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    assignee_user_id: Uuid,
) -> Result<Option<(DispositionStatus, Option<Timestamp>)>, AppError> {
    let row = sqlx::query(
        "SELECT d.status, d.completed_at
         FROM letter_dispositions d
         INNER JOIN incoming_letters i ON i.id = d.incoming_letter_id
         WHERE d.id = $1
           AND d.assignee_user_id = $2
           AND d.deleted_at IS NULL
           AND i.deleted_at IS NULL
         FOR UPDATE OF d",
    )
    .bind(id)
    .bind(assignee_user_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let status_raw: String = row.try_get("status")?;
    let completed_at = row
        .try_get::<Option<jiff_sqlx::Timestamp>, _>("completed_at")?
        .map(jiff_sqlx::Timestamp::to_jiff);
    Ok(Some((
        DispositionStatus::from_db(&status_raw)?,
        completed_at,
    )))
}

pub(in crate::modules::me_dispositions) async fn update_mine_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    assignee_user_id: Uuid,
    next_status: DispositionStatus,
    completion_note: &PatchField<String>,
    next_completed_at: Option<Timestamp>,
) -> Result<MyDisposition, AppError> {
    let sql = format!(
        "UPDATE letter_dispositions d
         SET status = $3,
             completion_note = CASE WHEN $4 THEN $5 ELSE d.completion_note END,
             completed_at = $6,
             updated_by_id = $2,
             updated_at = now()
         FROM incoming_letters i
         WHERE d.id = $1
           AND d.assignee_user_id = $2
           AND d.deleted_at IS NULL
           AND i.id = d.incoming_letter_id
           AND i.deleted_at IS NULL
         RETURNING {JOINED_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(assignee_user_id)
        .bind(next_status.as_db())
        .bind(completion_note.is_changed())
        .bind(completion_note.value())
        .bind(next_completed_at.map(ToSqlx::to_sqlx))
        .fetch_one(&mut **tx)
        .await?;
    map_my_disposition(&row)
}
