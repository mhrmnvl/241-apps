use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{LeaveTreatment, LeaveTypeRow};
use crate::modules::credentials::PresenceSubjectType;

const TYPE_COLUMNS: &str = "id, code, name, treatment, consumes_quota, annual_quota, \
     requires_document, applies_to, is_active";

#[derive(FromRow)]
struct LeaveTypeDbRow {
    id: Uuid,
    code: String,
    name: String,
    treatment: String,
    consumes_quota: bool,
    annual_quota: Option<i32>,
    requires_document: bool,
    applies_to: String,
    is_active: bool,
}

impl TryFrom<LeaveTypeDbRow> for LeaveTypeRow {
    type Error = AppError;

    fn try_from(row: LeaveTypeDbRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            code: row.code,
            name: row.name,
            treatment: LeaveTreatment::parse_db(&row.treatment)?,
            consumes_quota: row.consumes_quota,
            annual_quota: row.annual_quota,
            requires_document: row.requires_document,
            applies_to: PresenceSubjectType::parse_db(&row.applies_to)?,
            is_active: row.is_active,
        })
    }
}

pub(in crate::modules::leave) struct InsertLeaveTypeParams {
    pub code: String,
    pub name: String,
    pub treatment: LeaveTreatment,
    pub consumes_quota: bool,
    pub annual_quota: Option<i32>,
    pub requires_document: bool,
    pub applies_to: PresenceSubjectType,
}

pub(in crate::modules::leave) struct UpdateLeaveTypeParams {
    pub name: String,
    pub treatment: LeaveTreatment,
    pub consumes_quota: bool,
    pub annual_quota: Option<i32>,
    pub requires_document: bool,
    pub applies_to: PresenceSubjectType,
    pub is_active: bool,
}

pub(in crate::modules::leave) async fn list_leave_types(
    pool: &PgPool,
    include_inactive: bool,
) -> Result<Vec<LeaveTypeRow>, AppError> {
    let sql = format!(
        "SELECT {TYPE_COLUMNS} FROM leave_types \
         WHERE deleted_at IS NULL AND ($1::bool OR is_active = true) \
         ORDER BY name ASC, id ASC"
    );
    let rows: Vec<LeaveTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(include_inactive)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(LeaveTypeRow::try_from).collect()
}

pub(in crate::modules::leave) async fn find_leave_type<'e, E>(
    executor: E,
    id: Uuid,
    require_active: bool,
) -> Result<Option<LeaveTypeRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!(
        "SELECT {TYPE_COLUMNS} FROM leave_types \
         WHERE id = $1 AND deleted_at IS NULL AND ($2::bool = false OR is_active = true)"
    );
    let row: Option<LeaveTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(require_active)
        .fetch_optional(executor)
        .await?;
    row.map(LeaveTypeRow::try_from).transpose()
}

pub(in crate::modules::leave) async fn find_leave_type_for_update_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<LeaveTypeRow>, AppError> {
    let sql = format!(
        "SELECT {TYPE_COLUMNS} FROM leave_types WHERE id = $1 AND deleted_at IS NULL FOR UPDATE"
    );
    let row: Option<LeaveTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(LeaveTypeRow::try_from).transpose()
}

pub(in crate::modules::leave) async fn insert_leave_type(
    pool: &PgPool,
    params: InsertLeaveTypeParams,
) -> Result<LeaveTypeRow, AppError> {
    let sql = format!(
        "INSERT INTO leave_types \
         (code, name, treatment, consumes_quota, annual_quota, requires_document, applies_to, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, true) \
         RETURNING {TYPE_COLUMNS}"
    );
    let row: LeaveTypeDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(params.code)
        .bind(params.name)
        .bind(params.treatment.as_str())
        .bind(params.consumes_quota)
        .bind(params.annual_quota)
        .bind(params.requires_document)
        .bind(params.applies_to.as_str())
        .fetch_one(pool)
        .await?;
    LeaveTypeRow::try_from(row)
}

pub(in crate::modules::leave) async fn apply_leave_type_update_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    params: UpdateLeaveTypeParams,
) -> Result<LeaveTypeRow, AppError> {
    let sql = format!(
        "UPDATE leave_types \
         SET name = $2, treatment = $3, consumes_quota = $4, annual_quota = $5, \
             requires_document = $6, applies_to = $7, is_active = $8 \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {TYPE_COLUMNS}"
    );
    let row: LeaveTypeDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(params.name)
        .bind(params.treatment.as_str())
        .bind(params.consumes_quota)
        .bind(params.annual_quota)
        .bind(params.requires_document)
        .bind(params.applies_to.as_str())
        .bind(params.is_active)
        .fetch_one(&mut **tx)
        .await?;
    LeaveTypeRow::try_from(row)
}

pub(in crate::modules::leave) async fn soft_delete_leave_type(
    pool: &PgPool,
    id: Uuid,
) -> Result<LeaveTypeRow, AppError> {
    let mut tx = pool.begin().await?;
    let found = find_leave_type_for_update_in_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Jenis cuti/izin tidak ditemukan"))?;
    let in_use: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM leave_requests WHERE leave_type_id = $1 AND deleted_at IS NULL)",
    )
    .bind(found.id)
    .fetch_one(&mut *tx)
    .await?;
    if in_use {
        return Err(AppError::conflict(
            "LEAVE_TYPE_IN_USE",
            "Jenis cuti/izin tidak dapat dihapus karena masih digunakan pengajuan",
        ));
    }
    let sql = format!(
        "UPDATE leave_types SET deleted_at = now(), is_active = false \
         WHERE id = $1 AND deleted_at IS NULL RETURNING {TYPE_COLUMNS}"
    );
    let deleted: LeaveTypeDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(found.id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    LeaveTypeRow::try_from(deleted)
}
