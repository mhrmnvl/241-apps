mod reader;
mod writer;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

pub(super) use reader::{find_all, find_by_coa_account_id_tx, find_by_code_tx};
pub use reader::{find_cash_account_by_id_tx, list_active_bank_accounts};
pub(super) use writer::{clear_default_tx, create_tx, set_status, update_tx};

use super::domain::CashAccountRow;
use crate::shared::enums::CashAccountType;

pub(super) const SELECT_COLS: &str = "id, code, name, type, bank_name, account_number, \
    account_holder, coa_account_id, is_default, is_active, created_at, updated_at";

#[derive(FromRow)]
pub(super) struct CashAccountDbRow {
    id: Uuid,
    code: String,
    name: String,
    #[sqlx(rename = "type")]
    account_type: String,
    bank_name: Option<String>,
    account_number: Option<String>,
    account_holder: Option<String>,
    coa_account_id: Uuid,
    is_default: bool,
    is_active: bool,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<CashAccountDbRow> for CashAccountRow {
    type Error = AppError;

    fn try_from(row: CashAccountDbRow) -> Result<Self, Self::Error> {
        let account_type: CashAccountType = row
            .account_type
            .parse()
            .map_err(|err| AppError::internal(format!("invalid cash_account type: {err}")))?;
        Ok(Self {
            id: row.id,
            code: row.code,
            name: row.name,
            account_type,
            bank_name: row.bank_name,
            account_number: row.account_number,
            account_holder: row.account_holder,
            coa_account_id: row.coa_account_id,
            is_default: row.is_default,
            is_active: row.is_active,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(super) struct CreateCashAccountRepoInput {
    pub code: String,
    pub name: String,
    pub account_type: CashAccountType,
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    pub account_holder: Option<String>,
    pub coa_account_id: Uuid,
    pub is_default: bool,
    pub is_active: bool,
}

pub(super) struct UpdateCashAccountRepoInput {
    pub code: String,
    pub name: String,
    pub account_type: CashAccountType,
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    pub account_holder: Option<String>,
    pub is_default: Option<bool>,
    pub is_active: Option<bool>,
}

pub(super) fn map_write_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::Conflict {
            code: None,
            message: "Kode akun kas atau akun COA sudah digunakan".to_owned(),
        };
    }
    AppError::from(err)
}
