use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{CorrectableField, CorrectionChange, PresenceCorrectionRow};

#[derive(FromRow)]
struct CorrectionDbRow {
    id: Uuid,
    daily_presence_id: Uuid,
    field: String,
    previous_value: Option<String>,
    new_value: Option<String>,
    reason: String,
    actor_id: Uuid,
    created_at: DateTime<Utc>,
}

impl TryFrom<CorrectionDbRow> for PresenceCorrectionRow {
    type Error = AppError;

    fn try_from(row: CorrectionDbRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            daily_presence_id: row.daily_presence_id,
            field: CorrectableField::parse_db(&row.field)?,
            previous_value: row.previous_value,
            new_value: row.new_value,
            reason: row.reason,
            actor_id: row.actor_id,
            created_at: row.created_at,
        })
    }
}

pub(in crate::modules::daily_records) async fn list_for_daily_presence(
    pool: &PgPool,
    daily_presence_id: Uuid,
) -> Result<Vec<PresenceCorrectionRow>, AppError> {
    let rows: Vec<CorrectionDbRow> = sqlx::query_as(
        "SELECT id, daily_presence_id, field, previous_value, new_value, reason, actor_id, created_at \
         FROM presence_corrections \
         WHERE daily_presence_id = $1 \
         ORDER BY created_at DESC, id ASC",
    )
    .bind(daily_presence_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(PresenceCorrectionRow::try_from)
        .collect()
}

pub(in crate::modules::daily_records) async fn insert_corrections_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    daily_presence_id: Uuid,
    actor_id: Uuid,
    reason: &str,
    changes: &[CorrectionChange],
) -> Result<(), AppError> {
    if changes.is_empty() {
        return Ok(());
    }
    let fields: Vec<&str> = changes.iter().map(|c| c.field.as_str()).collect();
    let prevs: Vec<Option<&str>> = changes
        .iter()
        .map(|c| c.previous_value.as_deref())
        .collect();
    let nexts: Vec<Option<&str>> = changes.iter().map(|c| c.new_value.as_deref()).collect();

    sqlx::query(
        "INSERT INTO presence_corrections \
         (daily_presence_id, field, previous_value, new_value, reason, actor_id) \
         SELECT $1, f, prev, next_val, $5, $6 \
         FROM UNNEST($2::text[], $3::text[], $4::text[]) AS t(f, prev, next_val)",
    )
    .bind(daily_presence_id)
    .bind(&fields)
    .bind(&prevs)
    .bind(&nexts)
    .bind(reason)
    .bind(actor_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
