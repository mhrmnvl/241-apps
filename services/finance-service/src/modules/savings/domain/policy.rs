use platform_core::error::AppError;

use super::{
    ActiveSavingsDepositRef, MAX_NOTE_LEN, MAX_SEARCH_LEN, MAX_VOID_REASON_LEN, SavingsAccountRow,
    SavingsContextInput, SavingsTransactionRow, ValidatedSavingsRefs,
};
use crate::shared::enums::{CashierDepositStatus, FundKind, SavingsTxStatus, SavingsTxType};
use crate::shared::money::assert_positive_rupiah;

pub fn validate_optional_note(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_NOTE_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "notes")
            .with("max", MAX_NOTE_LEN));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn validate_void_reason(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "cancelReason"));
    }
    if trimmed.chars().count() > MAX_VOID_REASON_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "cancelReason")
            .with("max", MAX_VOID_REASON_LEN));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_search_term(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_SEARCH_LEN {
        return Err(AppError::bad_request("SEARCH_TOO_LONG").with("max", MAX_SEARCH_LEN));
    }
    Ok(Some(trimmed.to_owned()))
}

fn validate_common_refs(input: SavingsContextInput) -> Result<ValidatedSavingsRefs, AppError> {
    assert_positive_rupiah(input.amount, "amount")?;
    let account = input
        .account
        .ok_or_else(|| AppError::not_found("SAVINGS_ACCOUNT_NOT_FOUND"))?;
    if !account.is_active {
        return Err(AppError::bad_request("SAVINGS_ACCOUNT_INACTIVE"));
    }
    let cash_account = input
        .cash_account
        .ok_or_else(|| AppError::not_found("CASH_ACCOUNT_NOT_FOUND"))?;
    if !cash_account.is_active {
        return Err(AppError::bad_request("CASH_ACCOUNT_INACTIVE"));
    }
    let savings_fund = input
        .savings_fund
        .ok_or_else(|| AppError::not_found("SAVINGS_FUND_NOT_FOUND"))?;
    if savings_fund.kind != FundKind::Savings || !savings_fund.is_active {
        return Err(AppError::bad_request("SAVINGS_FUND_NOT_USABLE"));
    }
    let savings_liability_account = input.savings_liability_account.ok_or_else(|| {
        AppError::not_found("SYSTEM_ACCOUNT_NOT_FOUND").with("accountCode", "2101")
    })?;
    if !savings_liability_account.is_active || !savings_liability_account.is_posting {
        return Err(
            AppError::bad_request("SYSTEM_ACCOUNT_NOT_POSTABLE").with("accountCode", "2101")
        );
    }
    Ok(ValidatedSavingsRefs {
        account,
        cash_account,
        savings_fund,
        savings_liability_account,
    })
}

pub fn validate_savings_deposit_context(
    input: SavingsContextInput,
) -> Result<ValidatedSavingsRefs, AppError> {
    validate_common_refs(input)
}

pub fn validate_savings_withdrawal_context(
    input: SavingsContextInput,
) -> Result<ValidatedSavingsRefs, AppError> {
    let amount = input.amount;
    let refs = validate_common_refs(input)?;
    if refs.account.current_balance < amount {
        return Err(AppError::conflict("INSUFFICIENT_SAVINGS_BALANCE"));
    }
    Ok(refs)
}

pub fn assert_savings_tx_voidable(
    tx: &SavingsTransactionRow,
    account: &SavingsAccountRow,
) -> Result<(), AppError> {
    if tx.status == SavingsTxStatus::Voided {
        return Err(AppError::conflict("SAVINGS_TX_ALREADY_VOIDED"));
    }
    if matches!(
        tx.tx_type,
        SavingsTxType::Deposit | SavingsTxType::OpeningBalance
    ) && account.current_balance - tx.amount < 0
    {
        return Err(AppError::conflict("SAVINGS_VOID_BREAKS_BALANCE"));
    }
    Ok(())
}

pub fn assert_not_in_locked_deposit(
    active: Option<&ActiveSavingsDepositRef>,
) -> Result<(), AppError> {
    if let Some(deposit) = active
        && matches!(
            deposit.status,
            CashierDepositStatus::Submitted | CashierDepositStatus::Received
        )
    {
        return Err(AppError::conflict("SAVINGS_TX_DEPOSITED")
            .with("depositNumber", &deposit.deposit_number)
            .with("status", deposit.status));
    }
    Ok(())
}
