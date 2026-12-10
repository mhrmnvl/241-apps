pub(super) mod flows;
pub(super) mod receivables;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::shared::enums::{CashAccountType, FundKind, FundRestriction};

pub(super) struct CashAccountMetaRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: CashAccountType,
    pub is_default: bool,
    pub is_active: bool,
}

pub(super) struct FundMetaRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub restriction: FundRestriction,
    pub kind: FundKind,
    pub is_active: bool,
}

#[derive(FromRow)]
struct CashAccountDbRow {
    id: Uuid,
    code: String,
    name: String,
    account_type: String,
    is_default: bool,
    is_active: bool,
}

#[derive(FromRow)]
struct FundDbRow {
    id: Uuid,
    code: String,
    name: String,
    restriction: String,
    kind: String,
    is_active: bool,
}

pub(super) async fn list_all_cash_accounts(
    pool: &PgPool,
) -> Result<Vec<CashAccountMetaRow>, AppError> {
    let rows: Vec<CashAccountDbRow> = sqlx::query_as(
        "SELECT id, code, name, type AS account_type, is_default, is_active \
         FROM cash_accounts \
         WHERE deleted_at IS NULL \
         ORDER BY is_default DESC, code ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            let account_type = row
                .account_type
                .parse()
                .map_err(|err| AppError::internal(format!("invalid cash account type: {err}")))?;
            Ok(CashAccountMetaRow {
                id: row.id,
                code: row.code,
                name: row.name,
                account_type,
                is_default: row.is_default,
                is_active: row.is_active,
            })
        })
        .collect()
}

pub(super) async fn list_all_funds(pool: &PgPool) -> Result<Vec<FundMetaRow>, AppError> {
    let rows: Vec<FundDbRow> = sqlx::query_as(
        "SELECT id, code, name, restriction, kind, is_active \
         FROM funds \
         WHERE deleted_at IS NULL \
         ORDER BY sort_order ASC, code ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            let restriction = row
                .restriction
                .parse()
                .map_err(|err| AppError::internal(format!("invalid fund restriction: {err}")))?;
            let kind = row
                .kind
                .parse()
                .map_err(|err| AppError::internal(format!("invalid fund kind: {err}")))?;
            Ok(FundMetaRow {
                id: row.id,
                code: row.code,
                name: row.name,
                restriction,
                kind,
                is_active: row.is_active,
            })
        })
        .collect()
}

pub(super) async fn get_pending_approval_count(pool: &PgPool) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::BIGINT FROM cash_transactions WHERE status = 'PENDING_APPROVAL'",
    )
    .fetch_one(pool)
    .await?;
    Ok(count)
}
