use std::collections::HashMap;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::incoming::domain::{
    DispositionDto, DispositionStatus, ValidatedUpdateDisposition,
};
use crate::modules::incoming::repo::{DISPOSITION_COLS, DISPOSITION_COLS_ALIASED, map_disposition};

pub(in crate::modules::incoming) struct NewDispositionRecord {
    pub incoming_letter_id: Uuid,
    pub assignee_user_id: Uuid,
    pub assignee_name_snapshot: String,
    pub assignee_position_snapshot: Option<String>,
    pub instruction: String,
    pub due_date: Option<Date>,
    pub assigned_by_id: Uuid,
}

pub(in crate::modules::incoming) async fn list_by_incoming_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<DispositionDto>>, AppError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let sql = format!(
        "SELECT {DISPOSITION_COLS}
         FROM letter_dispositions
         WHERE incoming_letter_id = ANY($1)
           AND deleted_at IS NULL
         ORDER BY created_at ASC, id ASC"
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(ids)
        .fetch_all(pool)
        .await?;
    let mut grouped: HashMap<Uuid, Vec<DispositionDto>> = HashMap::new();
    for row in &rows {
        let dto = map_disposition(row)?;
        grouped.entry(dto.incoming_letter_id).or_default().push(dto);
    }
    Ok(grouped)
}

pub(in crate::modules::incoming) async fn list_by_incoming_id_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    incoming_letter_id: Uuid,
) -> Result<Vec<DispositionDto>, AppError> {
    let sql = format!(
        "SELECT {DISPOSITION_COLS}
         FROM letter_dispositions
         WHERE incoming_letter_id = $1
           AND deleted_at IS NULL
         ORDER BY created_at ASC, id ASC"
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(incoming_letter_id)
        .fetch_all(&mut **tx)
        .await?;
    rows.iter().map(map_disposition).collect()
}

pub(in crate::modules::incoming) async fn insert_disposition_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    record: &NewDispositionRecord,
) -> Result<DispositionDto, AppError> {
    let sql = format!(
        "INSERT INTO letter_dispositions (
            incoming_letter_id, assignee_user_id, assignee_name_snapshot,
            assignee_position_snapshot, instruction, due_date, status, assigned_by_id
         ) VALUES ($1, $2, $3, $4, $5, $6, 'PENDING', $7)
         RETURNING {DISPOSITION_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(record.incoming_letter_id)
        .bind(record.assignee_user_id)
        .bind(&record.assignee_name_snapshot)
        .bind(&record.assignee_position_snapshot)
        .bind(&record.instruction)
        .bind(record.due_date.map(ToSqlx::to_sqlx))
        .bind(record.assigned_by_id)
        .fetch_one(&mut **tx)
        .await?;
    map_disposition(&row)
}

pub(in crate::modules::incoming) async fn lock_active_disposition_for_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<DispositionDto>, AppError> {
    let sql = format!(
        "SELECT {DISPOSITION_COLS_ALIASED}
         FROM letter_dispositions d
         INNER JOIN incoming_letters i ON i.id = d.incoming_letter_id
         WHERE d.id = $1
           AND d.deleted_at IS NULL
           AND i.deleted_at IS NULL
         FOR UPDATE OF d"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.as_ref().map(map_disposition).transpose()
}

pub(in crate::modules::incoming) async fn update_disposition_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_id: Uuid,
    input: &ValidatedUpdateDisposition,
    next_status: DispositionStatus,
    next_completed_at: Option<Timestamp>,
) -> Result<DispositionDto, AppError> {
    let sql = format!(
        "UPDATE letter_dispositions
         SET instruction = COALESCE($3, instruction),
             due_date = CASE WHEN $4 THEN $5 ELSE due_date END,
             status = $6,
             completion_note = CASE WHEN $7 THEN $8 ELSE completion_note END,
             completed_at = $9,
             updated_by_id = $2,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {DISPOSITION_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(actor_id)
        .bind(&input.instruction)
        .bind(input.due_date.is_changed())
        .bind(input.due_date.value().copied().map(ToSqlx::to_sqlx))
        .bind(next_status.as_db())
        .bind(input.completion_note.is_changed())
        .bind(input.completion_note.value())
        .bind(next_completed_at.map(ToSqlx::to_sqlx))
        .fetch_one(&mut **tx)
        .await?;
    map_disposition(&row)
}

pub(in crate::modules::incoming) async fn soft_delete_disposition(
    pool: &PgPool,
    id: Uuid,
    actor_id: Uuid,
) -> Result<bool, AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE letter_dispositions
         SET deleted_at = now(), updated_at = now(), updated_by_id = $2
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(id)
    .bind(actor_id)
    .fetch_optional(pool)
    .await?;
    Ok(deleted.is_some())
}
