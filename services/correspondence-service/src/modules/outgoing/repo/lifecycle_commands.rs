use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::outgoing::domain::{
    LetterheadSnapshot, OutgoingLetter, OutgoingLetterStatus, SignerSnapshot,
};
use crate::modules::outgoing::repo::{OUTGOING_COLS, map_outgoing_letter, serialize_opt_json};

pub(in crate::modules::outgoing) struct IssueLetterDbPayload {
    pub sequence_number: i32,
    pub letter_number: String,
    pub letterhead_snapshot: LetterheadSnapshot,
    pub signer_snapshot: Option<SignerSnapshot>,
}

pub(in crate::modules::outgoing) async fn issue_locked_letter_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_id: Uuid,
    payload: &IssueLetterDbPayload,
) -> Result<OutgoingLetter, AppError> {
    let letterhead_json =
        serialize_opt_json(Some(&payload.letterhead_snapshot), "letterhead_snapshot")?;
    let signer_json = serialize_opt_json(payload.signer_snapshot.as_ref(), "signer_snapshot")?;
    let sql = format!(
        "UPDATE outgoing_letters
         SET status = $3,
             sequence_number = $4,
             letter_number = $5,
             letterhead_snapshot = $6,
             signer_snapshot = $7,
             issued_at = now(),
             issued_by_id = $2,
             updated_by_id = $2,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {OUTGOING_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(actor_id)
        .bind(OutgoingLetterStatus::Issued.as_db())
        .bind(payload.sequence_number)
        .bind(&payload.letter_number)
        .bind(letterhead_json)
        .bind(signer_json)
        .fetch_one(&mut **tx)
        .await?;
    map_outgoing_letter(&row)
}

pub(in crate::modules::outgoing) async fn void_locked_letter_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_id: Uuid,
    void_reason: &str,
) -> Result<OutgoingLetter, AppError> {
    let sql = format!(
        "UPDATE outgoing_letters
         SET status = $3,
             voided_at = now(),
             voided_by_id = $2,
             void_reason = $4,
             updated_by_id = $2,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {OUTGOING_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(actor_id)
        .bind(OutgoingLetterStatus::Voided.as_db())
        .bind(void_reason)
        .fetch_one(&mut **tx)
        .await?;
    map_outgoing_letter(&row)
}

pub(in crate::modules::outgoing) async fn soft_delete_locked_letter_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE outgoing_letters
         SET deleted_at = now(), updated_by_id = $2, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(actor_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
