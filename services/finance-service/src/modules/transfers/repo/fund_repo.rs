use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{ListTransfersFilter, order_by_sql};
use crate::modules::transfers::domain::FundTransferRecord;
use crate::shared::enums::TransferStatus;

const COLS: &str = "\
    id, document_number, transfer_date, cash_account_id, from_fund_id, to_fund_id, \
    amount, description, status, created_by_id, void_reason, voided_by_id, voided_at, journal_entry_id, \
    created_at, updated_at";

const WHERE_CLAUSE: &str = "\
    ($1::date IS NULL OR transfer_date >= $1) \
    AND ($2::date IS NULL OR transfer_date <= $2) \
    AND ($3::text IS NULL OR status = $3) \
    AND ($4::uuid IS NULL OR cash_account_id = $4) \
    AND ($5::uuid IS NULL OR from_fund_id = $5 OR to_fund_id = $5)";

#[derive(FromRow)]
struct FundTransferSqlRow {
    id: Uuid,
    document_number: String,
    transfer_date: jiff_sqlx::Date,
    cash_account_id: Uuid,
    from_fund_id: Uuid,
    to_fund_id: Uuid,
    amount: i64,
    description: String,
    status: String,
    created_by_id: Uuid,
    void_reason: Option<String>,
    voided_by_id: Option<Uuid>,
    voided_at: Option<jiff_sqlx::Timestamp>,
    journal_entry_id: Option<Uuid>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<FundTransferSqlRow> for FundTransferRecord {
    type Error = AppError;

    fn try_from(row: FundTransferSqlRow) -> Result<Self, Self::Error> {
        let status: TransferStatus = row
            .status
            .parse()
            .map_err(|err| AppError::internal(format!("invalid transfer status: {err}")))?;
        Ok(Self {
            id: row.id,
            document_number: row.document_number,
            transfer_date: row.transfer_date.to_jiff(),
            cash_account_id: row.cash_account_id,
            from_fund_id: row.from_fund_id,
            to_fund_id: row.to_fund_id,
            amount: row.amount,
            description: row.description,
            status,
            created_by_id: row.created_by_id,
            void_reason: row.void_reason,
            voided_by_id: row.voided_by_id,
            voided_at: row.voided_at.map(jiff_sqlx::Timestamp::to_jiff),
            journal_entry_id: row.journal_entry_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(in crate::modules::transfers) struct InsertFundTransferParams {
    pub id: Uuid,
    pub document_number: String,
    pub transfer_date: Date,
    pub cash_account_id: Uuid,
    pub from_fund_id: Uuid,
    pub to_fund_id: Uuid,
    pub amount: i64,
    pub description: String,
    pub created_by_id: Uuid,
    pub journal_entry_id: Uuid,
}

pub(in crate::modules::transfers) async fn find_paginated(
    pool: &PgPool,
    filter: &ListTransfersFilter,
) -> Result<(Vec<FundTransferRecord>, i64), AppError> {
    let status_str = filter.status.map(TransferStatus::as_str);
    let count_sql = format!("SELECT COUNT(*) FROM fund_transfers WHERE {WHERE_CLAUSE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(status_str)
        .bind(filter.cash_account_id)
        .bind(filter.fund_id)
        .fetch_one(pool)
        .await?;
    if total == 0 {
        return Ok((Vec::new(), 0));
    }

    let order = order_by_sql(filter.sort_by, filter.sort_order);
    let list_sql = format!(
        "SELECT {COLS} FROM fund_transfers WHERE {WHERE_CLAUSE} ORDER BY {order} LIMIT $6 OFFSET $7"
    );
    let rows: Vec<FundTransferSqlRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(status_str)
        .bind(filter.cash_account_id)
        .bind(filter.fund_id)
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;
    let records = rows
        .into_iter()
        .map(FundTransferRecord::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((records, total))
}

pub(in crate::modules::transfers) async fn find_by_id_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<FundTransferRecord>, AppError> {
    let sql = format!("SELECT {COLS} FROM fund_transfers WHERE id = $1 FOR UPDATE");
    let row: Option<FundTransferSqlRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(FundTransferRecord::try_from).transpose()
}

pub(in crate::modules::transfers) async fn insert_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: InsertFundTransferParams,
) -> Result<FundTransferRecord, AppError> {
    let sql = format!(
        "INSERT INTO fund_transfers \
         (id, document_number, transfer_date, cash_account_id, from_fund_id, to_fund_id, \
          amount, description, status, created_by_id, journal_entry_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'POSTED', $9, $10) \
         RETURNING {COLS}"
    );
    let row: FundTransferSqlRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(params.id)
        .bind(&params.document_number)
        .bind(jiff_sqlx::Date::from(params.transfer_date))
        .bind(params.cash_account_id)
        .bind(params.from_fund_id)
        .bind(params.to_fund_id)
        .bind(params.amount)
        .bind(&params.description)
        .bind(params.created_by_id)
        .bind(params.journal_entry_id)
        .fetch_one(&mut **tx)
        .await?;
    FundTransferRecord::try_from(row)
}

pub(in crate::modules::transfers) async fn mark_voided_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    void_reason: &str,
    actor_id: Uuid,
) -> Result<FundTransferRecord, AppError> {
    let sql = format!(
        "UPDATE fund_transfers \
         SET status = 'VOIDED', void_reason = $2, voided_by_id = $3, voided_at = now(), \
             updated_at = now() \
         WHERE id = $1 \
         RETURNING {COLS}"
    );
    let row: FundTransferSqlRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(void_reason)
        .bind(actor_id)
        .fetch_one(&mut **tx)
        .await?;
    FundTransferRecord::try_from(row)
}
