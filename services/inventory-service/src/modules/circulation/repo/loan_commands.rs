use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use service_kit::error::AppError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::modules::circulation::domain::format_loan_number;
use crate::modules::reference_data::domain::InventoryStatusKey;

#[derive(FromRow)]
pub(in crate::modules::circulation) struct LockedUnit {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub status_id: Uuid,
    pub condition_id: Uuid,
}

pub(in crate::modules::circulation) struct InsertLoanParams<'a> {
    pub loan_number: &'a str,
    pub requester_id: Uuid,
    pub expected_return_date: Date,
    pub purpose: &'a str,
    pub status_id: Uuid,
    pub unit_ids: &'a [Uuid],
}

pub(in crate::modules::circulation) async fn fetch_system_status_id(
    conn: &mut PgConnection,
    key: InventoryStatusKey,
) -> Result<Uuid, AppError> {
    let db_key = key.as_db();
    let id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM inventory_statuses WHERE system_key = $1")
            .bind(db_key)
            .fetch_optional(conn)
            .await?;
    id.ok_or_else(|| AppError::internal(format!("missing system status: {db_key}")))
}

pub(in crate::modules::circulation) async fn fetch_transaction_type_id(
    conn: &mut PgConnection,
    code: &str,
) -> Result<Uuid, AppError> {
    let id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM inventory_transaction_types WHERE code = $1")
            .bind(code)
            .fetch_optional(conn)
            .await?;
    id.ok_or_else(|| AppError::internal(format!("missing transaction type: {code}")))
}

pub(in crate::modules::circulation) async fn lock_active_units(
    conn: &mut PgConnection,
    unit_ids: &[Uuid],
) -> Result<Vec<LockedUnit>, AppError> {
    let rows: Vec<LockedUnit> = sqlx::query_as(
        "SELECT id, asset_id, status_id, condition_id
         FROM inventory_asset_units
         WHERE id = ANY($1) AND deleted_at IS NULL
         ORDER BY id ASC
         FOR UPDATE",
    )
    .bind(unit_ids)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

pub(in crate::modules::circulation) async fn all_assets_active(
    conn: &mut PgConnection,
    asset_ids: &[Uuid],
) -> Result<bool, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM inventory_assets WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(asset_ids)
    .fetch_one(conn)
    .await?;
    Ok(usize::try_from(count).unwrap_or(0) == asset_ids.len())
}

pub(in crate::modules::circulation) async fn all_units_lendable(
    conn: &mut PgConnection,
    unit_ids: &[Uuid],
) -> Result<bool, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM inventory_asset_units u
         JOIN inventory_statuses s ON s.id = u.status_id
         JOIN inventory_conditions c ON c.id = u.condition_id
         WHERE u.id = ANY($1) AND s.allow_transactions AND c.is_usable",
    )
    .bind(unit_ids)
    .fetch_one(conn)
    .await?;
    Ok(usize::try_from(count).unwrap_or(0) == unit_ids.len())
}

pub(in crate::modules::circulation) async fn allocate_loan_number(
    conn: &mut PgConnection,
    today: Date,
) -> Result<String, AppError> {
    let seq: i32 = sqlx::query_scalar(
        "INSERT INTO inventory_loan_counters (loan_date, last_seq)
         VALUES ($1, 1)
         ON CONFLICT (loan_date) DO UPDATE
         SET last_seq = inventory_loan_counters.last_seq + 1
         RETURNING last_seq",
    )
    .bind(today.to_sqlx())
    .fetch_one(conn)
    .await?;
    Ok(format_loan_number(today, seq))
}

pub(in crate::modules::circulation) async fn find_active_loan_workflow_id(
    conn: &mut PgConnection,
) -> Result<Option<Uuid>, AppError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM approval_workflows
         WHERE target_entity = 'InventoryLoan' AND is_active = true
         LIMIT 1",
    )
    .fetch_optional(conn)
    .await?;
    Ok(id)
}

pub(in crate::modules::circulation) async fn insert_loan_with_items(
    conn: &mut PgConnection,
    params: &InsertLoanParams<'_>,
) -> Result<Uuid, AppError> {
    let loan_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inventory_loans (
             loan_number, requester_id, expected_return_date, purpose, status_id
         )
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id",
    )
    .bind(params.loan_number)
    .bind(params.requester_id)
    .bind(params.expected_return_date.to_sqlx())
    .bind(params.purpose)
    .bind(params.status_id)
    .fetch_one(&mut *conn)
    .await?;

    sqlx::query(
        "INSERT INTO inventory_loan_items (loan_id, unit_id)
         SELECT $1, unit_id FROM UNNEST($2::uuid[]) AS unit_id",
    )
    .bind(loan_id)
    .bind(params.unit_ids)
    .execute(&mut *conn)
    .await?;

    Ok(loan_id)
}

pub(in crate::modules::circulation) async fn create_approval_instance_and_link(
    conn: &mut PgConnection,
    workflow_id: Uuid,
    loan_id: Uuid,
    status_id: Uuid,
) -> Result<Uuid, AppError> {
    let instance_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval_instances (workflow_id, reference_id, current_step_sequence, status_id)
         VALUES ($1, $2, 1, $3)
         RETURNING id",
    )
    .bind(workflow_id)
    .bind(loan_id)
    .bind(status_id)
    .fetch_one(&mut *conn)
    .await?;

    sqlx::query(
        "UPDATE inventory_loans
         SET workflow_instance_id = $2, updated_at = now()
         WHERE id = $1",
    )
    .bind(loan_id)
    .bind(instance_id)
    .execute(&mut *conn)
    .await?;

    Ok(instance_id)
}

pub(in crate::modules::circulation) async fn update_units_status(
    conn: &mut PgConnection,
    unit_ids: &[Uuid],
    new_status_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE inventory_asset_units
         SET status_id = $2, version = version + 1, updated_at = now()
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(unit_ids)
    .bind(new_status_id)
    .execute(conn)
    .await?;
    Ok(())
}
