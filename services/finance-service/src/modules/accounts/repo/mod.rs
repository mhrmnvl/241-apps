mod reader;
mod writer;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

pub use reader::{find_account_by_code_tx, find_account_by_id_tx};
pub(super) use reader::{find_all, get_usage, would_create_cycle};
pub use writer::allocate_cash_posting_coa_tx;
pub(super) use writer::{create, set_status, soft_delete, update};

use super::domain::AccountRow;
use crate::shared::enums::{AccountType, FundRestriction, NormalBalance};

pub(super) const SELECT_COLS: &str = "id, code, name, type, normal_balance, restriction, \
    parent_id, is_posting, is_system, is_active, created_at, updated_at";

#[derive(FromRow)]
pub(super) struct AccountDbRow {
    id: Uuid,
    code: String,
    name: String,
    #[sqlx(rename = "type")]
    account_type: String,
    normal_balance: String,
    restriction: Option<String>,
    parent_id: Option<Uuid>,
    is_posting: bool,
    is_system: bool,
    is_active: bool,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<AccountDbRow> for AccountRow {
    type Error = AppError;

    fn try_from(row: AccountDbRow) -> Result<Self, Self::Error> {
        let account_type: AccountType = row
            .account_type
            .parse()
            .map_err(|err| AppError::internal(format!("invalid account type: {err}")))?;
        let normal_balance: NormalBalance = row
            .normal_balance
            .parse()
            .map_err(|err| AppError::internal(format!("invalid normal_balance: {err}")))?;
        let restriction = row
            .restriction
            .map(|r| {
                r.parse::<FundRestriction>().map_err(|err| {
                    AppError::internal(format!("invalid account restriction: {err}"))
                })
            })
            .transpose()?;
        Ok(Self {
            id: row.id,
            code: row.code,
            name: row.name,
            account_type,
            normal_balance,
            restriction,
            parent_id: row.parent_id,
            is_posting: row.is_posting,
            is_system: row.is_system,
            is_active: row.is_active,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(super) struct ListAccountsFilter {
    pub account_type: Option<AccountType>,
    pub is_posting: Option<bool>,
    pub is_active: Option<bool>,
    pub search_pattern: Option<String>,
}

pub(super) struct CreateAccountRepoInput {
    pub code: String,
    pub name: String,
    pub account_type: AccountType,
    pub normal_balance: NormalBalance,
    pub restriction: Option<FundRestriction>,
    pub parent_id: Option<Uuid>,
    pub is_posting: bool,
    pub is_active: bool,
}

pub(super) struct UpdateAccountRepoInput {
    pub code: String,
    pub name: String,
    pub account_type: AccountType,
    pub normal_balance: NormalBalance,
    pub restriction: Option<FundRestriction>,
    pub parent_id: Option<Uuid>,
    pub is_posting: bool,
    pub is_active: Option<bool>,
}

pub(super) fn map_account_write_error(err: sqlx::Error, code: &str) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::Conflict {
            code: None,
            message: format!("Kode akun {code} sudah terdaftar"),
        };
    }
    AppError::from(err)
}
