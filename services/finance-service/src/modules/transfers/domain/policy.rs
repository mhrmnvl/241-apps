use platform_core::error::AppError;
use uuid::Uuid;

use super::model::{FundTransferJournalInput, MAX_DESCRIPTION_LEN, MAX_REASON_LEN};
use crate::modules::accounts::AccountRow;
use crate::modules::cash_accounts::CashAccountRow;
use crate::modules::funds::FundRow;
use crate::modules::ledger::PostJournalLineInput;
use crate::shared::enums::{FundKind, FundRestriction, TransferStatus};
use crate::shared::money::assert_positive_rupiah;

pub fn validate_transfer_basics(
    left_id: Uuid,
    right_id: Uuid,
    same_id_code: &str,
    amount: i64,
    description: &str,
) -> Result<String, AppError> {
    if left_id == right_id {
        return Err(AppError::bad_request(same_id_code));
    }
    assert_positive_rupiah(amount, "amount")?;
    let trimmed = description.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "transferDescription"));
    }
    if trimmed.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "transferDescription")
            .with("max", MAX_DESCRIPTION_LEN));
    }
    Ok(trimmed.to_owned())
}

pub fn normalize_void_reason(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "cancelReason"));
    }
    if trimmed.chars().count() > MAX_REASON_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "cancelReason")
            .with("max", MAX_REASON_LEN));
    }
    Ok(trimmed.to_owned())
}

pub fn assert_active_cash_account(
    account: Option<CashAccountRow>,
    role: &str,
) -> Result<CashAccountRow, AppError> {
    let acc = account.ok_or_else(|| {
        AppError::not_found("TRANSFER_ACCOUNT_NOT_FOUND").with("cashAccountRole", role)
    })?;
    if !acc.is_active {
        return Err(
            AppError::bad_request("TRANSFER_ACCOUNT_INACTIVE").with("cashAccountRole", role)
        );
    }
    Ok(acc)
}

pub fn assert_active_fund(fund: Option<FundRow>) -> Result<FundRow, AppError> {
    let f = fund.ok_or_else(|| AppError::not_found("FUND_NOT_FOUND"))?;
    if !f.is_active {
        return Err(AppError::bad_request("FUND_INACTIVE"));
    }
    Ok(f)
}

pub fn assert_operational_funds_for_transfer(
    from_fund: Option<FundRow>,
    to_fund: Option<FundRow>,
) -> Result<(FundRow, FundRow), AppError> {
    let from = from_fund.ok_or_else(|| AppError::not_found("SOURCE_FUND_NOT_FOUND"))?;
    let to = to_fund.ok_or_else(|| AppError::not_found("TARGET_FUND_NOT_FOUND"))?;
    if from.kind == FundKind::Savings || to.kind == FundKind::Savings {
        return Err(AppError::conflict("SAVINGS_TRANSFER_FORBIDDEN"));
    }
    if !from.is_active {
        return Err(AppError::bad_request("SOURCE_FUND_INACTIVE"));
    }
    if !to.is_active {
        return Err(AppError::bad_request("TARGET_FUND_INACTIVE"));
    }
    Ok((from, to))
}

pub fn assert_posted_transfer_voidable(
    status: TransferStatus,
    journal_entry_id: Option<Uuid>,
) -> Result<Uuid, AppError> {
    match (status, journal_entry_id) {
        (TransferStatus::Posted, Some(id)) => Ok(id),
        _ => Err(AppError::conflict("TRANSFER_NOT_VOIDABLE")),
    }
}

pub fn build_cash_transfer_journal_lines(
    from_cash_coa_id: Uuid,
    to_cash_coa_id: Uuid,
    fund_id: Uuid,
    amount: i64,
    description: &str,
) -> Vec<PostJournalLineInput> {
    vec![
        PostJournalLineInput {
            account_id: to_cash_coa_id,
            fund_id: Some(fund_id),
            category_id: None,
            debit: amount,
            credit: 0,
            memo: Some(description.to_owned()),
        },
        PostJournalLineInput {
            account_id: from_cash_coa_id,
            fund_id: Some(fund_id),
            category_id: None,
            debit: 0,
            credit: amount,
            memo: Some(description.to_owned()),
        },
    ]
}

pub fn build_fund_transfer_journal_lines(
    input: &FundTransferJournalInput<'_>,
) -> Result<Vec<PostJournalLineInput>, AppError> {
    let mut lines = vec![
        PostJournalLineInput {
            account_id: input.cash_coa_id,
            fund_id: Some(input.to_fund.id),
            category_id: None,
            debit: input.amount,
            credit: 0,
            memo: Some(input.description.clone()),
        },
        PostJournalLineInput {
            account_id: input.cash_coa_id,
            fund_id: Some(input.from_fund.id),
            category_id: None,
            debit: 0,
            credit: input.amount,
            memo: Some(input.description.clone()),
        },
    ];
    if input.from_fund.restriction != input.to_fund.restriction {
        append_equity_reclass_lines(&mut lines, input)?;
    }
    Ok(lines)
}

fn append_equity_reclass_lines(
    lines: &mut Vec<PostJournalLineInput>,
    input: &FundTransferJournalInput<'_>,
) -> Result<(), AppError> {
    let u3101 = assert_usable_equity_account(input.unrestricted_account, "3101")?;
    let r3201 = assert_usable_equity_account(input.restricted_account, "3201")?;
    let from_eq = if input.from_fund.restriction == FundRestriction::Unrestricted {
        u3101
    } else {
        r3201
    };
    let to_eq = if input.to_fund.restriction == FundRestriction::Unrestricted {
        u3101
    } else {
        r3201
    };
    lines.push(PostJournalLineInput {
        account_id: from_eq.id,
        fund_id: Some(input.from_fund.id),
        category_id: None,
        debit: input.amount,
        credit: 0,
        memo: Some(input.description.clone()),
    });
    lines.push(PostJournalLineInput {
        account_id: to_eq.id,
        fund_id: Some(input.to_fund.id),
        category_id: None,
        debit: 0,
        credit: input.amount,
        memo: Some(input.description.clone()),
    });
    Ok(())
}

fn assert_usable_equity_account<'a>(
    account: Option<&'a AccountRow>,
    code: &str,
) -> Result<&'a AccountRow, AppError> {
    let acc = account
        .ok_or_else(|| AppError::not_found("SYSTEM_ACCOUNT_NOT_FOUND").with("accountCode", code))?;
    if !acc.is_active || !acc.is_posting {
        return Err(AppError::bad_request("SYSTEM_ACCOUNT_NOT_POSTABLE").with("accountCode", code));
    }
    Ok(acc)
}
