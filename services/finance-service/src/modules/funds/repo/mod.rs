pub(super) mod category_repo;
pub(super) mod fund_repo;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

pub use category_repo::{find_category_by_id_tx, list_active_categories_by_fund_ids_tx};
pub use fund_repo::{find_fund_by_code_tx, find_fund_by_id_tx, find_funds_by_ids_tx};

use super::domain::{CategoryRow, FundRow};
use crate::shared::enums::{CategoryDirection, CategoryScope, FundKind, FundRestriction};

#[derive(FromRow)]
pub(super) struct FundDbRow {
    id: Uuid,
    code: String,
    name: String,
    restriction: String,
    kind: String,
    description: Option<String>,
    is_system: bool,
    is_active: bool,
    sort_order: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<FundDbRow> for FundRow {
    type Error = AppError;

    fn try_from(row: FundDbRow) -> Result<Self, Self::Error> {
        let restriction: FundRestriction = row
            .restriction
            .parse()
            .map_err(|err| AppError::internal(format!("invalid fund restriction: {err}")))?;
        let kind: FundKind = row
            .kind
            .parse()
            .map_err(|err| AppError::internal(format!("invalid fund kind: {err}")))?;
        Ok(Self {
            id: row.id,
            code: row.code,
            name: row.name,
            restriction,
            kind,
            description: row.description,
            is_system: row.is_system,
            is_active: row.is_active,
            sort_order: row.sort_order,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

#[derive(FromRow)]
pub(super) struct CategoryDbRow {
    id: Uuid,
    fund_id: Uuid,
    code: String,
    name: String,
    direction: String,
    scope: String,
    coa_account_id: Uuid,
    is_active: bool,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<CategoryDbRow> for CategoryRow {
    type Error = AppError;

    fn try_from(row: CategoryDbRow) -> Result<Self, Self::Error> {
        let direction: CategoryDirection = row
            .direction
            .parse()
            .map_err(|err| AppError::internal(format!("invalid category direction: {err}")))?;
        let scope: CategoryScope = row
            .scope
            .parse()
            .map_err(|err| AppError::internal(format!("invalid category scope: {err}")))?;
        Ok(Self {
            id: row.id,
            fund_id: row.fund_id,
            code: row.code,
            name: row.name,
            direction,
            scope,
            coa_account_id: row.coa_account_id,
            is_active: row.is_active,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(super) struct FundWriteInput {
    pub code: String,
    pub name: String,
    pub restriction: FundRestriction,
    pub kind: FundKind,
    pub description: Option<String>,
    pub sort_order: i32,
    pub is_active: bool,
}

pub(super) struct FundUpdateInput {
    pub code: String,
    pub name: String,
    pub restriction: FundRestriction,
    pub kind: FundKind,
    pub description: Option<String>,
    pub sort_order: i32,
    pub is_active: Option<bool>,
}

pub(super) struct CategoryWriteInput {
    pub fund_id: Uuid,
    pub code: String,
    pub name: String,
    pub direction: CategoryDirection,
    pub scope: CategoryScope,
    pub coa_account_id: Uuid,
    pub is_active: bool,
}

pub(super) struct CategoryUpdateInput {
    pub code: String,
    pub name: String,
    pub direction: CategoryDirection,
    pub scope: CategoryScope,
    pub coa_account_id: Uuid,
    pub is_active: Option<bool>,
}

pub(super) fn map_unique_error(err: sqlx::Error, message: String) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::Conflict {
            code: None,
            message,
        };
    }
    AppError::from(err)
}
