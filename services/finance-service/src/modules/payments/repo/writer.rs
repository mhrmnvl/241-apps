use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::CreatePaymentRepoInput;
use super::reader::find_by_id_on_conn;
use crate::modules::payments::domain::PaymentRow;

pub(in crate::modules::payments) async fn insert_payment_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &CreatePaymentRepoInput,
) -> Result<PaymentRow, AppError> {
    sqlx::query(
        "INSERT INTO student_payments \
            (id, receipt_number, payment_date, payer_user_id, cash_account_id, payment_method, \
             total_amount, proof_file_id, note, status, received_by_id, journal_entry_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'POSTED', $10, $11)",
    )
    .bind(input.id)
    .bind(&input.receipt_number)
    .bind(jiff_sqlx::Date::from(input.payment_date))
    .bind(input.payer_user_id)
    .bind(input.cash_account_id)
    .bind(input.payment_method.as_str())
    .bind(input.total_amount)
    .bind(input.proof_file_id)
    .bind(input.note.as_deref())
    .bind(input.received_by_id)
    .bind(input.journal_entry_id)
    .execute(&mut **tx)
    .await?;

    let base_time = Timestamp::now();
    for (idx, alloc) in input.allocations.iter().enumerate() {
        let offset_ms = i64::try_from(idx).unwrap_or(0);
        let created_at = base_time + SignedDuration::from_millis(offset_ms);
        sqlx::query(
            "INSERT INTO student_payment_allocations \
                (id, payment_id, bill_id, bill_item_id, amount, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(alloc.id)
        .bind(input.id)
        .bind(alloc.bill_id)
        .bind(alloc.bill_item_id)
        .bind(alloc.amount)
        .bind(jiff_sqlx::Timestamp::from(created_at))
        .execute(&mut **tx)
        .await?;
    }

    find_by_id_on_conn(&mut *tx, input.id)
        .await?
        .ok_or_else(|| AppError::internal("inserted payment missing"))
}

pub(in crate::modules::payments) async fn mark_voided_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    void_reason: &str,
    actor_id: Uuid,
) -> Result<PaymentRow, AppError> {
    sqlx::query(
        "UPDATE student_payments SET status = 'VOIDED', void_reason = $2, voided_by_id = $3, voided_at = now(), \
             updated_at = now() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(void_reason)
    .bind(actor_id)
    .execute(&mut **tx)
    .await?;
    find_by_id_on_conn(&mut *tx, id)
        .await?
        .ok_or_else(|| AppError::internal("voided payment missing"))
}
