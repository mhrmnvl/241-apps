use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::cashier_deposits::domain::UnremittedCashReceiptRow;
use crate::modules::cashier_deposits::repo::ListUnremittedFilter;
use crate::shared::enums::CashierDepositSourceType;

const QUERY_SQL: &str = "\
    SELECT sst.id, sst.slip_number, sst.transaction_date, ssa.user_id, \
           sst.cash_account_id, ca.name AS cash_account_name, \
           sst.amount, sst.processed_by, sst.note, sst.created_at \
    FROM student_savings_transactions sst \
    JOIN student_savings_accounts ssa ON ssa.id = sst.savings_account_id \
    JOIN cash_accounts ca ON ca.id = sst.cash_account_id \
    WHERE sst.status = 'POSTED' \
      AND sst.type = 'DEPOSIT' \
      AND ca.type = 'CASH' \
      AND NOT EXISTS ( \
          SELECT 1 FROM cashier_deposit_items cdi \
          WHERE cdi.savings_transaction_id = sst.id AND cdi.is_active = true \
      ) \
      AND ($1::uuid IS NULL OR sst.processed_by = $1) \
      AND ($2::uuid IS NULL OR sst.cash_account_id = $2) \
      AND ($3::date IS NULL OR sst.transaction_date >= $3) \
      AND ($4::date IS NULL OR sst.transaction_date <= $4) \
      AND ($5::text IS NULL \
           OR sst.slip_number ILIKE $5 ESCAPE '\\' \
           OR COALESCE(sst.note, '') ILIKE $5 ESCAPE '\\' \
           OR ssa.user_id = ANY($6))";

#[derive(FromRow)]
struct SavingsUnremittedRow {
    id: Uuid,
    slip_number: String,
    transaction_date: jiff_sqlx::Date,
    user_id: Uuid,
    cash_account_id: Uuid,
    cash_account_name: String,
    amount: i64,
    processed_by: Uuid,
    note: Option<String>,
    created_at: jiff_sqlx::Timestamp,
}

pub(super) async fn query(
    pool: &PgPool,
    filter: &ListUnremittedFilter,
) -> Result<Vec<UnremittedCashReceiptRow>, AppError> {
    let matched_ids: &[Uuid] = filter.savings_search_user_ids.as_deref().unwrap_or(&[]);
    let rows: Vec<SavingsUnremittedRow> = sqlx::query_as(QUERY_SQL)
        .bind(filter.received_by)
        .bind(filter.cash_account_id)
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(filter.search_pattern.as_deref())
        .bind(matched_ids)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(map_row).collect())
}

fn map_row(row: SavingsUnremittedRow) -> UnremittedCashReceiptRow {
    let desc = row
        .note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Setoran Tabungan Santri")
        .to_owned();
    UnremittedCashReceiptRow {
        source_type: CashierDepositSourceType::SavingsDeposit,
        source_id: row.id,
        document_number: row.slip_number,
        transaction_date: row.transaction_date.to_jiff(),
        description: desc,
        counterparty_user_id: Some(row.user_id),
        counterparty_name: String::new(),
        counterparty_code: String::new(),
        cash_account_id: row.cash_account_id,
        cash_account_name: row.cash_account_name,
        amount: row.amount,
        actor_id: row.processed_by,
        note: row.note,
        created_at: row.created_at.to_jiff(),
    }
}
