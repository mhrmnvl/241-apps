use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use super::loan_commands::LockedUnit;

#[derive(FromRow)]
pub(in crate::modules::circulation) struct LockedLoan {
    pub id: Uuid,
    pub loan_number: String,
    pub status_id: Uuid,
    pub actual_return_date: Option<jiff_sqlx::Date>,
}

pub(in crate::modules::circulation) struct ReturnItemUpdate {
    pub unit_id: Uuid,
    pub returned_condition_id: Uuid,
    pub notes: Option<String>,
}

pub(in crate::modules::circulation) async fn lock_loan(
    conn: &mut PgConnection,
    loan_id: Uuid,
) -> Result<Option<LockedLoan>, AppError> {
    let row: Option<LockedLoan> = sqlx::query_as(
        "SELECT id, loan_number, status_id, actual_return_date
         FROM inventory_loans
         WHERE id = $1
         FOR UPDATE",
    )
    .bind(loan_id)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

pub(in crate::modules::circulation) async fn fetch_loan_item_unit_ids(
    conn: &mut PgConnection,
    loan_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT unit_id
         FROM inventory_loan_items
         WHERE loan_id = $1
         ORDER BY id ASC",
    )
    .bind(loan_id)
    .fetch_all(conn)
    .await?;
    Ok(ids)
}

pub(in crate::modules::circulation) async fn all_conditions_exist(
    conn: &mut PgConnection,
    condition_ids: &[Uuid],
) -> Result<bool, AppError> {
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM inventory_conditions WHERE id = ANY($1)")
            .bind(condition_ids)
            .fetch_one(conn)
            .await?;
    Ok(usize::try_from(count).unwrap_or(0) == condition_ids.len())
}

pub(in crate::modules::circulation) async fn lock_units_by_ids(
    conn: &mut PgConnection,
    unit_ids: &[Uuid],
) -> Result<Vec<LockedUnit>, AppError> {
    let rows: Vec<LockedUnit> = sqlx::query_as(
        "SELECT id, asset_id, status_id, condition_id
         FROM inventory_asset_units
         WHERE id = ANY($1)
         ORDER BY id ASC
         FOR UPDATE",
    )
    .bind(unit_ids)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

pub(in crate::modules::circulation) async fn apply_loan_return(
    conn: &mut PgConnection,
    loan_id: Uuid,
    loan_returned_id: Uuid,
    available_id: Uuid,
    return_date: Date,
    items: &[ReturnItemUpdate],
) -> Result<(), AppError> {
    let unit_ids: Vec<Uuid> = items.iter().map(|i| i.unit_id).collect();
    let cond_ids: Vec<Uuid> = items.iter().map(|i| i.returned_condition_id).collect();
    let notes: Vec<Option<String>> = items.iter().map(|i| i.notes.clone()).collect();

    sqlx::query(
        "UPDATE inventory_loan_items AS li
         SET returned_condition_id = v.cond_id,
             notes = v.notes
         FROM UNNEST($2::uuid[], $3::uuid[], $4::text[]) AS v(unit_id, cond_id, notes)
         WHERE li.loan_id = $1 AND li.unit_id = v.unit_id",
    )
    .bind(loan_id)
    .bind(&unit_ids)
    .bind(&cond_ids)
    .bind(&notes)
    .execute(&mut *conn)
    .await?;

    sqlx::query(
        "UPDATE inventory_asset_units AS u
         SET status_id = $1,
             condition_id = v.cond_id,
             version = u.version + 1,
             updated_at = now()
         FROM UNNEST($2::uuid[], $3::uuid[]) AS v(unit_id, cond_id)
         WHERE u.id = v.unit_id",
    )
    .bind(available_id)
    .bind(&unit_ids)
    .bind(&cond_ids)
    .execute(&mut *conn)
    .await?;

    sqlx::query(
        "UPDATE inventory_loans
         SET status_id = $2,
             actual_return_date = $3,
             updated_at = now()
         WHERE id = $1",
    )
    .bind(loan_id)
    .bind(loan_returned_id)
    .bind(return_date.to_sqlx())
    .execute(&mut *conn)
    .await?;

    Ok(())
}
