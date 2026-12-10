use std::collections::BTreeSet;
use std::str::FromStr;

use platform_core::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::cashier_deposits::domain::{
    CashierDepositSourceRef, DepositCandidateSourceRow,
};
use crate::shared::enums::{
    CashAccountType, CashierDepositSourceType, CategoryDirection, PaymentMethod, SavingsTxType,
};

#[derive(FromRow)]
struct CandidateDbRow {
    id: Uuid,
    doc_number: String,
    status: String,
    subtype: String,
    cash_account_type: String,
    amount: i64,
    active_deposit_id: Option<Uuid>,
}

pub(in crate::modules::cashier_deposits) async fn lock_candidate_sources_tx(
    tx: &mut Transaction<'_, Postgres>,
    items: &[CashierDepositSourceRef],
) -> Result<Vec<DepositCandidateSourceRow>, AppError> {
    let payment_ids = collect_sorted_ids(items, CashierDepositSourceType::BillPayment);
    let savings_ids = collect_sorted_ids(items, CashierDepositSourceType::SavingsDeposit);
    let cash_tx_ids = collect_sorted_ids(items, CashierDepositSourceType::CashInflow);

    let mut candidates = Vec::with_capacity(items.len());
    if !payment_ids.is_empty() {
        candidates.extend(lock_payments_tx(tx, &payment_ids).await?);
    }
    if !savings_ids.is_empty() {
        candidates.extend(lock_savings_tx(tx, &savings_ids).await?);
    }
    if !cash_tx_ids.is_empty() {
        candidates.extend(lock_cash_txs_tx(tx, &cash_tx_ids).await?);
    }
    Ok(candidates)
}

fn collect_sorted_ids(
    items: &[CashierDepositSourceRef],
    source_type: CashierDepositSourceType,
) -> Vec<Uuid> {
    items
        .iter()
        .filter(|i| i.source_type == source_type)
        .map(|i| i.source_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn parse_enum<T: FromStr>(raw: &str, label: &str) -> Result<T, AppError>
where
    T::Err: std::fmt::Display,
{
    raw.parse()
        .map_err(|err| AppError::internal(format!("invalid {label}: {err}")))
}

async fn lock_payments_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<Vec<DepositCandidateSourceRow>, AppError> {
    let _: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM student_payments WHERE id = ANY($1) ORDER BY id FOR UPDATE",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;

    let rows: Vec<CandidateDbRow> = sqlx::query_as(
        "SELECT sp.id, sp.receipt_number AS doc_number, sp.status, sp.payment_method AS subtype, \
                ca.type AS cash_account_type, sp.total_amount AS amount, \
                (SELECT cdi.deposit_id FROM cashier_deposit_items cdi \
                 WHERE cdi.payment_id = sp.id AND cdi.is_active = true LIMIT 1) AS active_deposit_id \
         FROM student_payments sp \
         JOIN cash_accounts ca ON ca.id = sp.cash_account_id \
         WHERE sp.id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(DepositCandidateSourceRow {
                source_type: CashierDepositSourceType::BillPayment,
                source_id: row.id,
                document_number: row.doc_number,
                source_status: row.status,
                cash_account_type: parse_enum::<CashAccountType>(
                    &row.cash_account_type,
                    "cash account type",
                )?,
                payment_method: Some(parse_enum::<PaymentMethod>(&row.subtype, "payment method")?),
                savings_type: None,
                cash_direction: None,
                amount: row.amount,
                active_deposit_id: row.active_deposit_id,
            })
        })
        .collect()
}

async fn lock_savings_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<Vec<DepositCandidateSourceRow>, AppError> {
    let _: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM student_savings_transactions WHERE id = ANY($1) ORDER BY id FOR UPDATE",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;

    let rows: Vec<CandidateDbRow> = sqlx::query_as(
        "SELECT sst.id, sst.slip_number AS doc_number, sst.status, sst.type AS subtype, \
                ca.type AS cash_account_type, sst.amount, \
                (SELECT cdi.deposit_id FROM cashier_deposit_items cdi \
                 WHERE cdi.savings_transaction_id = sst.id AND cdi.is_active = true LIMIT 1) AS active_deposit_id \
         FROM student_savings_transactions sst \
         JOIN cash_accounts ca ON ca.id = sst.cash_account_id \
         WHERE sst.id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(DepositCandidateSourceRow {
                source_type: CashierDepositSourceType::SavingsDeposit,
                source_id: row.id,
                document_number: row.doc_number,
                source_status: row.status,
                cash_account_type: parse_enum::<CashAccountType>(
                    &row.cash_account_type,
                    "cash account type",
                )?,
                payment_method: None,
                savings_type: Some(parse_enum::<SavingsTxType>(&row.subtype, "savings type")?),
                cash_direction: None,
                amount: row.amount,
                active_deposit_id: row.active_deposit_id,
            })
        })
        .collect()
}

async fn lock_cash_txs_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<Vec<DepositCandidateSourceRow>, AppError> {
    let _: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM cash_transactions WHERE id = ANY($1) ORDER BY id FOR UPDATE",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;

    let rows: Vec<CandidateDbRow> = sqlx::query_as(
        "SELECT ct.id, ct.document_number AS doc_number, ct.status, ct.direction AS subtype, \
                ca.type AS cash_account_type, ct.amount, \
                (SELECT cdi.deposit_id FROM cashier_deposit_items cdi \
                 WHERE cdi.cash_transaction_id = ct.id AND cdi.is_active = true LIMIT 1) AS active_deposit_id \
         FROM cash_transactions ct \
         JOIN cash_accounts ca ON ca.id = ct.cash_account_id \
         WHERE ct.id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(DepositCandidateSourceRow {
                source_type: CashierDepositSourceType::CashInflow,
                source_id: row.id,
                document_number: row.doc_number,
                source_status: row.status,
                cash_account_type: parse_enum::<CashAccountType>(
                    &row.cash_account_type,
                    "cash account type",
                )?,
                payment_method: None,
                savings_type: None,
                cash_direction: Some(parse_enum::<CategoryDirection>(
                    &row.subtype,
                    "cash direction",
                )?),
                amount: row.amount,
                active_deposit_id: row.active_deposit_id,
            })
        })
        .collect()
}
