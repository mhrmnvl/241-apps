use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::accounts::AccountRow;
use crate::modules::funds::{CategoryRow, FundRow};
use crate::shared::enums::{AccountType, CategoryDirection, FundKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveCheck {
    Enforce,
    Skip,
}

impl ActiveCheck {
    #[must_use]
    pub const fn from_flag(enforce: bool) -> Self {
        if enforce { Self::Enforce } else { Self::Skip }
    }

    #[must_use]
    pub const fn is_enforced(self) -> bool {
        matches!(self, Self::Enforce)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FeeTypeActiveChecks {
    pub fund: ActiveCheck,
    pub category: ActiveCheck,
    pub receivable_coa: ActiveCheck,
    pub revenue_coa: ActiveCheck,
}

impl FeeTypeActiveChecks {
    #[must_use]
    pub const fn all() -> Self {
        Self {
            fund: ActiveCheck::Enforce,
            category: ActiveCheck::Enforce,
            receivable_coa: ActiveCheck::Enforce,
            revenue_coa: ActiveCheck::Enforce,
        }
    }
}

pub fn validate_fee_type_refs(
    fund: Option<&FundRow>,
    category: Option<&CategoryRow>,
    receivable_coa: Option<&AccountRow>,
    revenue_coa: Option<&AccountRow>,
    check_active: FeeTypeActiveChecks,
) -> Result<(), AppError> {
    let fund = validate_fund_ref(fund, check_active.fund)?;
    validate_category_ref(category, fund.id, check_active.category)?;
    validate_coa_ref(
        receivable_coa,
        AccountType::Asset,
        check_active.receivable_coa,
        "Akun COA piutang",
    )?;
    validate_coa_ref(
        revenue_coa,
        AccountType::Revenue,
        check_active.revenue_coa,
        "Akun COA pendapatan",
    )?;
    Ok(())
}

fn validate_fund_ref(
    fund: Option<&FundRow>,
    check_active: ActiveCheck,
) -> Result<&FundRow, AppError> {
    let fund = fund.ok_or_else(|| AppError::not_found("Dana tidak ditemukan"))?;
    if fund.kind == FundKind::Savings {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            "Jenis biaya tidak boleh merujuk pada dana TABUNGAN",
        ));
    }
    if check_active.is_enforced() && !fund.is_active {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            "Dana sedang tidak aktif",
        ));
    }
    Ok(fund)
}

fn validate_category_ref(
    category: Option<&CategoryRow>,
    fund_id: Uuid,
    check_active: ActiveCheck,
) -> Result<(), AppError> {
    let cat = category.ok_or_else(|| AppError::not_found("Kategori transaksi tidak ditemukan"))?;
    if cat.fund_id != fund_id {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            "Kategori transaksi tidak termasuk pada dana yang dipilih",
        ));
    }
    if cat.direction != CategoryDirection::Inflow {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            "Jenis biaya harus merujuk pada kategori transaksi INFLOW",
        ));
    }
    if check_active.is_enforced() && !cat.is_active {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            "Kategori transaksi sedang tidak aktif",
        ));
    }
    Ok(())
}

fn validate_coa_ref(
    account: Option<&AccountRow>,
    expected_type: AccountType,
    check_active: ActiveCheck,
    label: &str,
) -> Result<(), AppError> {
    let acc = account.ok_or_else(|| AppError::not_found(format!("{label} tidak ditemukan")))?;
    if acc.account_type != expected_type
        || !acc.is_posting
        || (check_active.is_enforced() && !acc.is_active)
    {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            format!(
                "{label} harus berupa akun posting {} yang aktif",
                expected_type.as_str()
            ),
        ));
    }
    Ok(())
}
