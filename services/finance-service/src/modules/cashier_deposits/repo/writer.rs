use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::reader::find_by_id_on_conn;
use super::{CreateDepositRepoInput, DepositItemRepoInput, UpdateDepositRepoInput};
use crate::modules::cashier_deposits::domain::CashierDepositRow;
use crate::shared::enums::CashierDepositSourceType;

pub(in crate::modules::cashier_deposits) async fn create_draft_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &CreateDepositRepoInput,
) -> Result<CashierDepositRow, AppError> {
    sqlx::query(
        "INSERT INTO cashier_deposits \
         (id, deposit_number, deposit_date, submitted_by, total_amount, status, note) \
         VALUES ($1, $2, $3, $4, $5, 'DRAFT', $6)",
    )
    .bind(input.id)
    .bind(&input.deposit_number)
    .bind(jiff_sqlx::Date::from(input.deposit_date))
    .bind(input.submitted_by)
    .bind(input.total_amount)
    .bind(input.note.as_deref())
    .execute(&mut **tx)
    .await
    .map_err(map_deposit_conflict)?;

    insert_items_tx(tx, input.id, &input.items).await?;
    find_by_id_on_conn(&mut *tx, input.id)
        .await?
        .ok_or_else(|| AppError::internal("Setoran kasir gagal dimuat setelah dibuat"))
}

pub(in crate::modules::cashier_deposits) async fn update_draft_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &UpdateDepositRepoInput,
) -> Result<CashierDepositRow, AppError> {
    sqlx::query("DELETE FROM cashier_deposit_items WHERE deposit_id = $1")
        .bind(input.id)
        .execute(&mut **tx)
        .await?;

    sqlx::query(
        "UPDATE cashier_deposits \
         SET deposit_date = $2, \
             total_amount = $3, \
             status = 'DRAFT', \
             note = $4, \
             rejection_reason = NULL, \
             received_by = NULL, \
             received_at = NULL, \
             submitted_at = NULL, \
             updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(input.id)
    .bind(jiff_sqlx::Date::from(input.deposit_date))
    .bind(input.total_amount)
    .bind(input.note.as_deref())
    .execute(&mut **tx)
    .await?;

    insert_items_tx(tx, input.id, &input.items).await?;
    find_by_id_on_conn(&mut *tx, input.id)
        .await?
        .ok_or_else(|| AppError::internal("Setoran kasir gagal dimuat setelah diperbarui"))
}

pub(in crate::modules::cashier_deposits) async fn mark_submitted_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    submitted_by: Uuid,
    submitted_at: Timestamp,
) -> Result<CashierDepositRow, AppError> {
    sqlx::query(
        "UPDATE cashier_deposits \
         SET status = 'SUBMITTED', submitted_by = $2, submitted_at = $3, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(submitted_by)
    .bind(jiff_sqlx::Timestamp::from(submitted_at))
    .execute(&mut **tx)
    .await?;

    find_by_id_on_conn(&mut *tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Setoran kasir gagal dimuat setelah diajukan"))
}

pub(in crate::modules::cashier_deposits) async fn mark_received_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    received_by: Uuid,
    received_at: Timestamp,
) -> Result<CashierDepositRow, AppError> {
    sqlx::query(
        "UPDATE cashier_deposits \
         SET status = 'RECEIVED', received_by = $2, received_at = $3, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(received_by)
    .bind(jiff_sqlx::Timestamp::from(received_at))
    .execute(&mut **tx)
    .await?;

    find_by_id_on_conn(&mut *tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Setoran kasir gagal dimuat setelah diterima"))
}

pub(in crate::modules::cashier_deposits) async fn mark_rejected_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    received_by: Uuid,
    received_at: Timestamp,
    rejection_reason: &str,
) -> Result<CashierDepositRow, AppError> {
    sqlx::query("UPDATE cashier_deposit_items SET is_active = false WHERE deposit_id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await?;

    sqlx::query(
        "UPDATE cashier_deposits \
         SET status = 'REJECTED', \
             received_by = $2, \
             received_at = $3, \
             rejection_reason = $4, \
             updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(received_by)
    .bind(jiff_sqlx::Timestamp::from(received_at))
    .bind(rejection_reason)
    .execute(&mut **tx)
    .await?;

    find_by_id_on_conn(&mut *tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Setoran kasir gagal dimuat setelah ditolak"))
}

async fn insert_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    deposit_id: Uuid,
    items: &[DepositItemRepoInput],
) -> Result<(), AppError> {
    let base_time = Timestamp::now();
    for (idx, item) in items.iter().enumerate() {
        let offset_ms = i64::try_from(idx).unwrap_or(0);
        let created_at = base_time + SignedDuration::from_millis(offset_ms);
        let (payment_id, savings_id, cash_tx_id) = split_source_fk(item);
        sqlx::query(
            "INSERT INTO cashier_deposit_items \
             (id, deposit_id, source_type, payment_id, savings_transaction_id, \
              cash_transaction_id, amount, is_active, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, true, $8)",
        )
        .bind(item.id)
        .bind(deposit_id)
        .bind(item.source_type.as_str())
        .bind(payment_id)
        .bind(savings_id)
        .bind(cash_tx_id)
        .bind(item.amount)
        .bind(jiff_sqlx::Timestamp::from(created_at))
        .execute(&mut **tx)
        .await
        .map_err(map_deposit_conflict)?;
    }
    Ok(())
}

fn split_source_fk(item: &DepositItemRepoInput) -> (Option<Uuid>, Option<Uuid>, Option<Uuid>) {
    match item.source_type {
        CashierDepositSourceType::BillPayment => (Some(item.source_id), None, None),
        CashierDepositSourceType::SavingsDeposit => (None, Some(item.source_id), None),
        CashierDepositSourceType::CashInflow => (None, None, Some(item.source_id)),
    }
}

fn map_deposit_conflict(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::Conflict {
            code: None,
            message: "Salah satu penerimaan tunai sudah terdaftar pada setoran aktif lain"
                .to_owned(),
        };
    }
    AppError::from(err)
}
