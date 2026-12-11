use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::incoming::domain::{
    IncomingFileMeta, IncomingLetter, IncomingLetterUrgency, ValidatedCreateIncoming,
    ValidatedUpdateIncoming,
};
use crate::modules::incoming::repo::{
    INCOMING_COLS, list_by_incoming_id_in_tx, map_incoming_letter,
};

pub(in crate::modules::incoming) async fn allocate_agenda_number_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    year: i32,
) -> Result<i32, AppError> {
    Ok(sqlx::query_scalar(
        "INSERT INTO incoming_agenda_counters (id, year, last_number)
         VALUES (gen_random_uuid(), $1, 1)
         ON CONFLICT (year) DO UPDATE
         SET last_number = incoming_agenda_counters.last_number + 1
         RETURNING last_number",
    )
    .bind(year)
    .fetch_one(&mut **tx)
    .await?)
}

pub(in crate::modules::incoming) async fn insert_incoming_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    agenda_number: i32,
    actor_id: Uuid,
    input: &ValidatedCreateIncoming,
) -> Result<IncomingLetter, AppError> {
    let sql = format!(
        "INSERT INTO incoming_letters (
            agenda_year, agenda_number, origin_letter_number, letter_date, received_date,
            sender_name, subject, urgency, summary, created_by_id
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {INCOMING_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(input.agenda_year)
        .bind(agenda_number)
        .bind(&input.origin_letter_number)
        .bind(input.letter_date.to_sqlx())
        .bind(input.received_date.to_sqlx())
        .bind(&input.sender_name)
        .bind(&input.subject)
        .bind(input.urgency.as_db())
        .bind(&input.summary)
        .bind(actor_id)
        .fetch_one(&mut **tx)
        .await?;
    map_incoming_letter(&row)
}

pub(in crate::modules::incoming) async fn update_incoming_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_id: Uuid,
    input: &ValidatedUpdateIncoming,
) -> Result<IncomingLetter, AppError> {
    let sql = format!(
        "UPDATE incoming_letters
         SET origin_letter_number = COALESCE($3, origin_letter_number),
             letter_date = COALESCE($4, letter_date),
             received_date = COALESCE($5, received_date),
             sender_name = COALESCE($6, sender_name),
             subject = COALESCE($7, subject),
             urgency = COALESCE($8, urgency),
             summary = CASE WHEN $9 THEN $10 ELSE summary END,
             updated_by_id = $2,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {INCOMING_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(actor_id)
        .bind(&input.origin_letter_number)
        .bind(input.letter_date.map(ToSqlx::to_sqlx))
        .bind(input.received_date.map(ToSqlx::to_sqlx))
        .bind(&input.sender_name)
        .bind(&input.subject)
        .bind(input.urgency.map(IncomingLetterUrgency::as_db))
        .bind(input.summary.is_changed())
        .bind(input.summary.value())
        .fetch_one(&mut **tx)
        .await?;
    map_incoming_letter(&row)
}

pub(in crate::modules::incoming) async fn soft_delete_incoming_with_dispositions_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_id: Uuid,
) -> Result<bool, AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE incoming_letters
         SET deleted_at = now(), updated_at = now(), updated_by_id = $2
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(id)
    .bind(actor_id)
    .fetch_optional(&mut **tx)
    .await?;
    if deleted.is_none() {
        return Ok(false);
    }
    sqlx::query(
        "UPDATE letter_dispositions
         SET deleted_at = now(), updated_at = now(), updated_by_id = $2
         WHERE incoming_letter_id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(actor_id)
    .execute(&mut **tx)
    .await?;
    Ok(true)
}

pub(in crate::modules::incoming) async fn set_incoming_file(
    pool: &PgPool,
    id: Uuid,
    actor_id: Uuid,
    meta: &IncomingFileMeta,
) -> Result<(IncomingLetter, Option<String>), AppError> {
    let mut tx = pool.begin().await?;
    let previous: Option<Option<String>> = sqlx::query_scalar(
        "SELECT file_storage_key
         FROM incoming_letters
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let previous_key =
        previous.ok_or_else(|| AppError::not_found("Surat masuk tidak ditemukan"))?;
    let sql = format!(
        "UPDATE incoming_letters
         SET file_storage_key = $3,
             file_original_name = $4,
             file_mime_type = $5,
             file_size_bytes = $6,
             updated_by_id = $2,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {INCOMING_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(actor_id)
        .bind(&meta.storage_key)
        .bind(&meta.original_name)
        .bind(&meta.mime_type)
        .bind(meta.size_bytes)
        .fetch_one(&mut *tx)
        .await?;
    let mut letter = map_incoming_letter(&row)?;
    letter.dispositions = list_by_incoming_id_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok((letter, previous_key))
}
