use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::cashier_deposits::domain::UnremittedCashReceiptRow;
use crate::modules::cashier_deposits::repo::ListUnremittedFilter;
use crate::shared::enums::CashierDepositSourceType;

const QUERY_SQL: &str = "\
    SELECT sp.id, sp.receipt_number, sp.payment_date, sp.payer_user_id, \
           first_bill.payer_name_snapshot AS payer_name, \
           first_bill.payer_code_snapshot AS payer_code, \
           sp.cash_account_id, ca.name AS cash_account_name, \
           sp.total_amount, sp.received_by, sp.note, sp.created_at \
    FROM student_payments sp \
    JOIN cash_accounts ca ON ca.id = sp.cash_account_id \
    LEFT JOIN LATERAL ( \
        SELECT sb.payer_name_snapshot, sb.payer_code_snapshot \
        FROM student_payment_allocations spa \
        JOIN student_bills sb ON sb.id = spa.bill_id \
        WHERE spa.payment_id = sp.id \
        ORDER BY spa.created_at ASC, spa.id ASC \
        LIMIT 1 \
    ) first_bill ON true \
    WHERE sp.status = 'POSTED' \
      AND sp.payment_method = 'CASH' \
      AND ca.type = 'CASH' \
      AND NOT EXISTS ( \
          SELECT 1 FROM cashier_deposit_items cdi \
          WHERE cdi.payment_id = sp.id AND cdi.is_active = true \
      ) \
      AND ($1::uuid IS NULL OR sp.received_by = $1) \
      AND ($2::uuid IS NULL OR sp.cash_account_id = $2) \
      AND ($3::date IS NULL OR sp.payment_date >= $3) \
      AND ($4::date IS NULL OR sp.payment_date <= $4) \
      AND ($5::text IS NULL OR sp.receipt_number ILIKE $5 ESCAPE '\\' \
           OR EXISTS ( \
               SELECT 1 FROM student_payment_allocations spa \
               JOIN student_bills sb ON sb.id = spa.bill_id \
               WHERE spa.payment_id = sp.id \
                 AND (sb.payer_name_snapshot ILIKE $5 ESCAPE '\\' \
                      OR sb.payer_code_snapshot ILIKE $5 ESCAPE '\\') \
           ))";

#[derive(FromRow)]
struct BillPaymentUnremittedRow {
    id: Uuid,
    receipt_number: String,
    payment_date: jiff_sqlx::Date,
    payer_user_id: Uuid,
    payer_name: Option<String>,
    payer_code: Option<String>,
    cash_account_id: Uuid,
    cash_account_name: String,
    total_amount: i64,
    received_by: Uuid,
    note: Option<String>,
    created_at: jiff_sqlx::Timestamp,
}

pub(super) async fn query(
    pool: &PgPool,
    filter: &ListUnremittedFilter,
) -> Result<Vec<UnremittedCashReceiptRow>, AppError> {
    let rows: Vec<BillPaymentUnremittedRow> = sqlx::query_as(QUERY_SQL)
        .bind(filter.received_by)
        .bind(filter.cash_account_id)
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(filter.search_pattern.as_deref())
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(map_row).collect())
}

fn map_row(row: BillPaymentUnremittedRow) -> UnremittedCashReceiptRow {
    UnremittedCashReceiptRow {
        source_type: CashierDepositSourceType::BillPayment,
        source_id: row.id,
        document_number: row.receipt_number,
        transaction_date: row.payment_date.to_jiff(),
        description: "Pembayaran Tagihan".to_owned(),
        counterparty_user_id: Some(row.payer_user_id),
        counterparty_name: row.payer_name.unwrap_or_default(),
        counterparty_code: row.payer_code.unwrap_or_default(),
        cash_account_id: row.cash_account_id,
        cash_account_name: row.cash_account_name,
        amount: row.total_amount,
        actor_id: row.received_by,
        note: row.note,
        created_at: row.created_at.to_jiff(),
    }
}
