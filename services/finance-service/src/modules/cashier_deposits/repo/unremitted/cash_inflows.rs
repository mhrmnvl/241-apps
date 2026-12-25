use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::cashier_deposits::domain::UnremittedCashReceiptRow;
use crate::modules::cashier_deposits::repo::ListUnremittedFilter;
use crate::shared::enums::CashierDepositSourceType;

const QUERY_SQL: &str = "\
    SELECT ct.id, ct.document_number, ct.transaction_date, ct.description, \
           tc.name AS category_name, ct.counterparty, \
           ct.cash_account_id, ca.name AS cash_account_name, \
           ct.amount, ct.created_by_id, ct.created_at \
    FROM cash_transactions ct \
    JOIN cash_accounts ca ON ca.id = ct.cash_account_id \
    JOIN transaction_categories tc ON tc.id = ct.category_id \
    WHERE ct.status = 'APPROVED' \
      AND ct.direction = 'INFLOW' \
      AND ca.type = 'CASH' \
      AND NOT EXISTS ( \
          SELECT 1 FROM cashier_deposit_items cdi \
          WHERE cdi.cash_transaction_id = ct.id AND cdi.is_active = true \
      ) \
      AND ($1::uuid IS NULL OR ct.created_by_id = $1) \
      AND ($2::uuid IS NULL OR ct.cash_account_id = $2) \
      AND ($3::date IS NULL OR ct.transaction_date >= $3) \
      AND ($4::date IS NULL OR ct.transaction_date <= $4) \
      AND ($5::text IS NULL \
           OR ct.document_number ILIKE $5 ESCAPE '\\' \
           OR ct.description ILIKE $5 ESCAPE '\\' \
           OR COALESCE(ct.counterparty, '') ILIKE $5 ESCAPE '\\')";

#[derive(FromRow)]
struct CashInflowUnremittedRow {
    id: Uuid,
    document_number: String,
    transaction_date: jiff_sqlx::Date,
    description: String,
    category_name: String,
    counterparty: Option<String>,
    cash_account_id: Uuid,
    cash_account_name: String,
    amount: i64,
    created_by_id: Uuid,
    created_at: jiff_sqlx::Timestamp,
}

pub(super) async fn query(
    pool: &PgPool,
    filter: &ListUnremittedFilter,
) -> Result<Vec<UnremittedCashReceiptRow>, AppError> {
    let rows: Vec<CashInflowUnremittedRow> = sqlx::query_as(QUERY_SQL)
        .bind(filter.received_by_id)
        .bind(filter.cash_account_id)
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(filter.search_pattern.as_deref())
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(map_row).collect())
}

fn map_row(row: CashInflowUnremittedRow) -> UnremittedCashReceiptRow {
    let trimmed = row.description.trim();
    let desc = if trimmed.is_empty() {
        row.category_name
    } else {
        trimmed.to_owned()
    };
    UnremittedCashReceiptRow {
        source_type: CashierDepositSourceType::CashInflow,
        source_id: row.id,
        document_number: row.document_number,
        transaction_date: row.transaction_date.to_jiff(),
        description: Some(desc),
        counterparty_user_id: None,
        counterparty_name: row.counterparty.unwrap_or_default(),
        counterparty_code: String::new(),
        cash_account_id: row.cash_account_id,
        cash_account_name: row.cash_account_name,
        amount: row.amount,
        actor_id: row.created_by_id,
        note: Some(row.description),
        created_at: row.created_at.to_jiff(),
    }
}
