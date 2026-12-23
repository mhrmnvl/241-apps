use platform_core::error::AppError;
use platform_core::patch::PatchField;

use super::model::{
    CashTxJournalInput, CashTxRefsInput, MAX_COUNTERPARTY_LEN, MAX_DESCRIPTION_LEN, MAX_REASON_LEN,
    ValidatedCashTxRefs,
};
use crate::modules::ledger::PostJournalLineInput;
use crate::shared::enums::{CategoryDirection, FundKind};
use crate::shared::money::assert_positive_rupiah;

pub fn normalize_description(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "transactionDescription"));
    }
    if trimmed.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "transactionDescription")
            .with("max", MAX_DESCRIPTION_LEN));
    }
    Ok(trimmed.to_owned())
}

pub fn normalize_counterparty(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_COUNTERPARTY_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "counterparty")
            .with("max", MAX_COUNTERPARTY_LEN));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn apply_counterparty_patch(
    current: Option<String>,
    patch: PatchField<String>,
) -> Result<Option<String>, AppError> {
    match patch.normalize() {
        PatchField::Unchanged => Ok(current),
        PatchField::Clear => Ok(None),
        PatchField::Set(value) => normalize_counterparty(Some(&value)),
    }
}

pub fn normalize_reason(raw: &str, label: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", label));
    }
    if trimmed.chars().count() > MAX_REASON_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", MAX_REASON_LEN));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_cash_tx_refs(input: CashTxRefsInput<'_>) -> Result<ValidatedCashTxRefs, AppError> {
    let description = normalize_description(input.description)?;
    assert_positive_rupiah(input.amount, "amount")?;
    let counterparty = normalize_counterparty(input.counterparty)?;

    let cash_account = input
        .cash_account
        .ok_or_else(|| AppError::not_found("CASH_ACCOUNT_NOT_FOUND"))?;
    if !cash_account.is_active {
        return Err(AppError::bad_request("CASH_ACCOUNT_INACTIVE"));
    }
    let fund = input
        .fund
        .ok_or_else(|| AppError::not_found("FUND_NOT_FOUND"))?;
    if fund.kind == FundKind::Savings {
        return Err(AppError::conflict("SAVINGS_TRANSFER_FORBIDDEN"));
    }
    if !fund.is_active {
        return Err(AppError::bad_request("FUND_INACTIVE"));
    }
    let category = input
        .category
        .ok_or_else(|| AppError::not_found("CATEGORY_NOT_FOUND"))?;
    if category.fund_id != fund.id {
        return Err(AppError::bad_request("CATEGORY_NOT_IN_FUND"));
    }
    if !category.is_active {
        return Err(AppError::bad_request("CATEGORY_INACTIVE"));
    }
    if category.direction != input.direction {
        return Err(AppError::bad_request("CATEGORY_DIRECTION_MISMATCH"));
    }
    Ok(ValidatedCashTxRefs {
        cash_account,
        fund,
        category,
        description,
        counterparty,
    })
}

pub fn build_cash_tx_journal_lines(input: CashTxJournalInput) -> Vec<PostJournalLineInput> {
    let cash_memo = input
        .counterparty
        .clone()
        .or_else(|| Some(input.description.clone()));
    if input.direction == CategoryDirection::Inflow {
        return vec![
            PostJournalLineInput {
                account_id: input.cash_coa_account_id,
                fund_id: Some(input.fund_id),
                category_id: None,
                debit: input.amount,
                credit: 0,
                memo: cash_memo,
            },
            PostJournalLineInput {
                account_id: input.category_coa_account_id,
                fund_id: Some(input.fund_id),
                category_id: Some(input.category_id),
                debit: 0,
                credit: input.amount,
                memo: Some(input.description),
            },
        ];
    }
    vec![
        PostJournalLineInput {
            account_id: input.category_coa_account_id,
            fund_id: Some(input.fund_id),
            category_id: Some(input.category_id),
            debit: input.amount,
            credit: 0,
            memo: cash_memo,
        },
        PostJournalLineInput {
            account_id: input.cash_coa_account_id,
            fund_id: Some(input.fund_id),
            category_id: None,
            debit: 0,
            credit: input.amount,
            memo: Some(input.description),
        },
    ]
}
