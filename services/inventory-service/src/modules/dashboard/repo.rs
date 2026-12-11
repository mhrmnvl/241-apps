use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};

use crate::modules::dashboard::domain::{
    AssetDashboardDto, InventoryNamedTotalDto, LoanDashboardDto,
};

#[derive(FromRow)]
struct NamedTotalRow {
    name: String,
    total: i64,
}

#[derive(FromRow)]
struct LoanCountsRow {
    active: i64,
    overdue: i64,
}

impl From<NamedTotalRow> for InventoryNamedTotalDto {
    fn from(row: NamedTotalRow) -> Self {
        Self {
            name: row.name,
            total: row.total,
        }
    }
}

pub(super) async fn fetch_asset_dashboard(pool: &PgPool) -> Result<AssetDashboardDto, AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;

    let status_rows: Vec<NamedTotalRow> = sqlx::query_as(
        "SELECT s.name, COUNT(*)::BIGINT AS total
         FROM inventory_asset_units u
         JOIN inventory_assets a ON a.id = u.asset_id
         JOIN inventory_statuses s ON s.id = u.status_id
         WHERE u.deleted_at IS NULL AND a.deleted_at IS NULL
         GROUP BY s.name
         ORDER BY s.name ASC",
    )
    .fetch_all(&mut *tx)
    .await?;

    let condition_rows: Vec<NamedTotalRow> = sqlx::query_as(
        "SELECT c.name, COUNT(*)::BIGINT AS total
         FROM inventory_asset_units u
         JOIN inventory_assets a ON a.id = u.asset_id
         JOIN inventory_conditions c ON c.id = u.condition_id
         WHERE u.deleted_at IS NULL AND a.deleted_at IS NULL
         GROUP BY c.name
         ORDER BY c.name ASC",
    )
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;

    let by_status = status_rows.into_iter().map(Into::into).collect();
    let by_condition = condition_rows.into_iter().map(Into::into).collect();
    Ok(AssetDashboardDto::from_groups(by_status, by_condition))
}

pub(super) async fn fetch_loan_dashboard(
    pool: &PgPool,
    today: Date,
) -> Result<LoanDashboardDto, AppError> {
    let counts: LoanCountsRow = sqlx::query_as(
        "SELECT
             COUNT(*)::BIGINT AS active,
             COUNT(*) FILTER (WHERE l.expected_return_date < $1)::BIGINT AS overdue
         FROM inventory_loans l
         JOIN inventory_statuses s ON s.id = l.status_id
         WHERE l.actual_return_date IS NULL
           AND s.system_key = 'LOAN_APPROVED'",
    )
    .bind(today.to_sqlx())
    .fetch_one(pool)
    .await?;

    Ok(LoanDashboardDto {
        active: counts.active,
        overdue: counts.overdue,
    })
}
