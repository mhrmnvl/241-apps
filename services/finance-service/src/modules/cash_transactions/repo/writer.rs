use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::reader::find_by_id;
use crate::modules::cash_transactions::domain::CashTransactionRecord;
use crate::shared::enums::{CashTransactionStatus, CategoryDirection};

pub(in crate::modules::cash_transactions) struct InsertCashTxParams {
    pub id: Uuid,
    pub document_number: String,
    pub direction: CategoryDirection,
    pub transaction_date: Date,
    pub cash_account_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub amount: i64,
    pub description: String,
    pub counterparty: Option<String>,
    pub status: CashTransactionStatus,
    pub budget_warning_confirmed: bool,
    pub created_by_id: Uuid,
    pub submitted_at: Option<Timestamp>,
    pub approved_by_id: Option<Uuid>,
    pub approved_at: Option<Timestamp>,
    pub journal_entry_id: Option<Uuid>,
}

pub(in crate::modules::cash_transactions) struct UpdateCashTxParams {
    pub id: Uuid,
    pub transaction_date: Date,
    pub cash_account_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub amount: i64,
    pub description: String,
    pub counterparty: Option<String>,
}

pub(in crate::modules::cash_transactions) struct ApproveCashTxParams {
    pub id: Uuid,
    pub approved_by_id: Uuid,
    pub approved_at: Timestamp,
    pub journal_entry_id: Uuid,
    pub budget_warning_confirmed: bool,
}

pub(in crate::modules::cash_transactions) async fn insert_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: InsertCashTxParams,
) -> Result<CashTransactionRecord, AppError> {
    sqlx::query(
        "INSERT INTO cash_transactions \
         (id, document_number, direction, transaction_date, cash_account_id, fund_id, category_id, \
          amount, description, counterparty, status, budget_warning_confirmed, created_by_id, \
          submitted_at, approved_by_id, approved_at, journal_entry_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)",
    )
    .bind(params.id)
    .bind(&params.document_number)
    .bind(params.direction.as_str())
    .bind(jiff_sqlx::Date::from(params.transaction_date))
    .bind(params.cash_account_id)
    .bind(params.fund_id)
    .bind(params.category_id)
    .bind(params.amount)
    .bind(&params.description)
    .bind(&params.counterparty)
    .bind(params.status.as_str())
    .bind(params.budget_warning_confirmed)
    .bind(params.created_by_id)
    .bind((params.submitted_at).map(jiff_sqlx::Timestamp::from))
    .bind(params.approved_by_id)
    .bind((params.approved_at).map(jiff_sqlx::Timestamp::from))
    .bind(params.journal_entry_id)
    .execute(&mut **tx)
    .await?;
    reload_tx(tx, params.id).await
}

pub(in crate::modules::cash_transactions) async fn update_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: UpdateCashTxParams,
) -> Result<CashTransactionRecord, AppError> {
    sqlx::query(
        "UPDATE cash_transactions \
         SET transaction_date = $2, cash_account_id = $3, fund_id = $4, category_id = $5, \
             amount = $6, description = $7, counterparty = $8, status = 'DRAFT', \
             rejection_reason = NULL, updated_at = now() \
         WHERE id = $1",
    )
    .bind(params.id)
    .bind(jiff_sqlx::Date::from(params.transaction_date))
    .bind(params.cash_account_id)
    .bind(params.fund_id)
    .bind(params.category_id)
    .bind(params.amount)
    .bind(&params.description)
    .bind(&params.counterparty)
    .execute(&mut **tx)
    .await?;
    reload_tx(tx, params.id).await
}

pub(in crate::modules::cash_transactions) async fn submit_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    submitted_at: Timestamp,
) -> Result<CashTransactionRecord, AppError> {
    sqlx::query(
        "UPDATE cash_transactions \
         SET status = 'PENDING_APPROVAL', submitted_at = $2, rejection_reason = NULL, updated_at = now() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(jiff_sqlx::Timestamp::from(submitted_at))
    .execute(&mut **tx)
    .await?;
    reload_tx(tx, id).await
}

pub(in crate::modules::cash_transactions) async fn approve_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: ApproveCashTxParams,
) -> Result<CashTransactionRecord, AppError> {
    sqlx::query(
        "UPDATE cash_transactions \
         SET status = 'APPROVED', approved_by_id = $2, approved_at = $3, journal_entry_id = $4, \
             budget_warning_confirmed = $5, updated_at = now() \
         WHERE id = $1",
    )
    .bind(params.id)
    .bind(params.approved_by_id)
    .bind(jiff_sqlx::Timestamp::from(params.approved_at))
    .bind(params.journal_entry_id)
    .bind(params.budget_warning_confirmed)
    .execute(&mut **tx)
    .await?;
    reload_tx(tx, params.id).await
}

pub(in crate::modules::cash_transactions) async fn reject_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    rejection_reason: &str,
) -> Result<CashTransactionRecord, AppError> {
    sqlx::query(
        "UPDATE cash_transactions \
         SET status = 'REJECTED', rejection_reason = $2, updated_at = now() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(rejection_reason)
    .execute(&mut **tx)
    .await?;
    reload_tx(tx, id).await
}

pub(in crate::modules::cash_transactions) async fn void_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    void_reason: &str,
    actor_id: Uuid,
) -> Result<CashTransactionRecord, AppError> {
    sqlx::query(
        "UPDATE cash_transactions \
         SET status = 'VOIDED', void_reason = $2, voided_by_id = $3, voided_at = now(), \
             updated_at = now() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(void_reason)
    .bind(actor_id)
    .execute(&mut **tx)
    .await?;
    reload_tx(tx, id).await
}

async fn reload_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<CashTransactionRecord, AppError> {
    find_by_id(&mut **tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Cash transaction could not be loaded after the update"))
}
