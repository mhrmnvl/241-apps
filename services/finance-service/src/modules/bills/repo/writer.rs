use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::ApplyAdjustmentRepoInput;
use super::reader::find_by_id_on_conn;
use crate::modules::bills::domain::{BillPaidUpdate, BillRow};

pub(in crate::modules::bills) async fn apply_adjustment_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &ApplyAdjustmentRepoInput,
) -> Result<BillRow, AppError> {
    sqlx::query(
        "INSERT INTO student_bill_adjustments \
            (id, bill_id, bill_item_id, kind, amount, reason, approved_by_id, journal_entry_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(input.id)
    .bind(input.bill_id)
    .bind(input.bill_item_id)
    .bind(input.kind.as_str())
    .bind(input.amount)
    .bind(&input.reason)
    .bind(input.approved_by_id)
    .bind(input.journal_entry_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "UPDATE student_bill_items \
         SET waived_amount = $2, written_off_amount = $3, updated_at = now() \
         WHERE id = $1",
    )
    .bind(input.bill_item_id)
    .bind(input.new_item_waived_amount)
    .bind(input.new_item_written_off_amount)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "UPDATE student_bills \
         SET waived_amount = $2, written_off_amount = $3, status = $4, updated_at = now() \
         WHERE id = $1",
    )
    .bind(input.bill_id)
    .bind(input.new_bill_waived_amount)
    .bind(input.new_bill_written_off_amount)
    .bind(input.new_bill_status.as_str())
    .execute(&mut **tx)
    .await?;

    find_by_id_on_conn(&mut *tx, input.bill_id)
        .await?
        .ok_or_else(|| AppError::internal("adjusted bill missing"))
}

pub(in crate::modules::bills) async fn mark_voided_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    void_reason: &str,
    actor_id: Uuid,
) -> Result<BillRow, AppError> {
    sqlx::query(
        "UPDATE student_bill_items SET is_voided = true, updated_at = now() WHERE bill_id = $1",
    )
    .bind(id)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "UPDATE student_bills SET status = 'VOIDED', void_reason = $2, voided_by_id = $3, voided_at = now(), \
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
        .ok_or_else(|| AppError::internal("voided bill missing"))
}

pub async fn apply_paid_amounts_tx(
    tx: &mut Transaction<'_, Postgres>,
    updates: &[BillPaidUpdate],
) -> Result<Vec<BillRow>, AppError> {
    let mut results = Vec::with_capacity(updates.len());
    for update in updates {
        for item in &update.items {
            sqlx::query(
                "UPDATE student_bill_items SET paid_amount = $2, updated_at = now() WHERE id = $1",
            )
            .bind(item.bill_item_id)
            .bind(item.new_paid_amount)
            .execute(&mut **tx)
            .await?;
        }
        sqlx::query(
            "UPDATE student_bills SET paid_amount = $2, status = $3, updated_at = now() \
             WHERE id = $1",
        )
        .bind(update.bill_id)
        .bind(update.new_paid_amount)
        .bind(update.new_status.as_str())
        .execute(&mut **tx)
        .await?;
        let bill = find_by_id_on_conn(&mut *tx, update.bill_id)
            .await?
            .ok_or_else(|| AppError::internal("updated bill missing"))?;
        results.push(bill);
    }
    Ok(results)
}
