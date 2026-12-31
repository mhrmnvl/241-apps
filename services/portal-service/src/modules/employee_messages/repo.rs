use jiff::Timestamp;
use service_kit::error::AppError;
use service_kit::sql::is_unique_violation;
use sqlx::{AssertSqlSafe, FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{EmployeeMessageAdminDto, PublishedMessage};
use crate::shared::content::published::PUBLISHED;
use crate::shared::content::table::{ContentRow, ContentTable, PublicationRow};

#[derive(FromRow)]
pub(super) struct EmployeeMessageRow {
    id: Uuid,
    employee_id: Uuid,
    message: String,
    #[sqlx(flatten)]
    pub publication: PublicationRow,
}

impl ContentRow for EmployeeMessageRow {
    const TABLE: ContentTable = ContentTable::EmployeeMessages;
    const COLUMNS: &'static str = "id, employee_id, message,
        status, published_at, scheduled_at, version, created_at, updated_at, deleted_at";
}

impl From<EmployeeMessageRow> for EmployeeMessageAdminDto {
    fn from(row: EmployeeMessageRow) -> Self {
        Self {
            id: row.id,
            employee_id: row.employee_id,
            employee_name: None,
            employee_position: None,
            message: row.message,
            publication: row.publication.into(),
        }
    }
}

#[derive(FromRow)]
struct PublishedMessageRow {
    id: Uuid,
    employee_id: Uuid,
    message: String,
}

pub(super) async fn list_published(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<PublishedMessage>, AppError> {
    let sql =
        format!("SELECT id, employee_id, message FROM portal_employee_messages WHERE {PUBLISHED}");
    let rows: Vec<PublishedMessageRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| PublishedMessage {
            id: row.id,
            employee_id: row.employee_id,
            message: row.message,
        })
        .collect())
}

pub(super) async fn insert_message_tx(
    tx: &mut Transaction<'_, Postgres>,
    created_by_id: Uuid,
    employee_id: Uuid,
    message: &str,
) -> Result<Uuid, AppError> {
    let added = sqlx::query_scalar(
        "INSERT INTO portal_employee_messages (employee_id, message, created_by_id)
         VALUES ($1, $2, $3)
         RETURNING id",
    )
    .bind(employee_id)
    .bind(message)
    .bind(created_by_id)
    .fetch_one(&mut **tx)
    .await;
    match added {
        Err(err) if is_unique_violation(&err) => Err(message_exists()),
        added => Ok(added?),
    }
}

pub(super) fn message_exists() -> AppError {
    AppError::conflict("EMPLOYEE_MESSAGE_EXISTS")
}

pub(super) async fn update_message_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    message: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE portal_employee_messages SET message = $2, version = version + 1 WHERE id = $1",
    )
    .bind(id)
    .bind(message)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
