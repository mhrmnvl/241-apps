use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::journals::domain::{OpeningAccountRef, OpeningFundRef};
use crate::shared::enums::{FundKind, FundRestriction};

#[derive(Debug, Clone)]
pub(crate) struct CategoryRef {
    pub fund_id: Uuid,
    pub code: String,
    pub is_active: bool,
}

#[derive(FromRow)]
struct AccountRow {
    id: Uuid,
    code: String,
    is_active: bool,
    is_posting: bool,
}

#[derive(FromRow)]
struct FundRow {
    id: Uuid,
    code: String,
    restriction: String,
    kind: String,
    is_active: bool,
}

#[derive(FromRow)]
struct CategoryRow {
    id: Uuid,
    fund_id: Uuid,
    code: String,
    is_active: bool,
}

pub(crate) async fn load_accounts_by_ids_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, OpeningAccountRef>, AppError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<AccountRow> = sqlx::query_as(
        "SELECT id, code, is_active, is_posting FROM accounts \
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            (
                row.id,
                OpeningAccountRef {
                    id: row.id,
                    code: row.code,
                    is_active: row.is_active,
                    is_posting: row.is_posting,
                },
            )
        })
        .collect())
}

pub(crate) async fn find_account_id_by_code_tx(
    tx: &mut Transaction<'_, Postgres>,
    code: &str,
) -> Result<Option<Uuid>, AppError> {
    Ok(
        sqlx::query_scalar("SELECT id FROM accounts WHERE code = $1 AND deleted_at IS NULL")
            .bind(code)
            .fetch_optional(&mut **tx)
            .await?,
    )
}

pub(crate) async fn load_funds_by_ids_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, OpeningFundRef>, AppError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<FundRow> = sqlx::query_as(
        "SELECT id, code, restriction, kind, is_active FROM funds \
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;

    let mut map = HashMap::with_capacity(rows.len());
    for row in rows {
        let restriction: FundRestriction = row
            .restriction
            .parse()
            .map_err(|err| AppError::internal(format!("invalid fund restriction: {err}")))?;
        let kind: FundKind = row
            .kind
            .parse()
            .map_err(|err| AppError::internal(format!("invalid fund kind: {err}")))?;
        map.insert(
            row.id,
            OpeningFundRef {
                id: row.id,
                code: row.code,
                restriction,
                kind,
                is_active: row.is_active,
            },
        );
    }
    Ok(map)
}

pub(crate) async fn load_categories_by_ids_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, CategoryRef>, AppError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<CategoryRow> = sqlx::query_as(
        "SELECT id, fund_id, code, is_active FROM transaction_categories \
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            (
                row.id,
                CategoryRef {
                    fund_id: row.fund_id,
                    code: row.code,
                    is_active: row.is_active,
                },
            )
        })
        .collect())
}
