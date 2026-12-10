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
    same_id_message: &str,
    amount: i64,
    description: &str,
) -> Result<String, AppError> {
    if left_id == right_id {
        return Err(AppError::bad_request(same_id_message));
    }
    assert_positive_rupiah(amount, "amount")?;
    let trimmed = description.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("Deskripsi transfer wajib diisi"));
    }
    if trimmed.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(AppError::bad_request(format!(
            "Deskripsi transfer maksimal {MAX_DESCRIPTION_LEN} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub fn normalize_void_reason(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("Alasan pembatalan wajib diisi"));
    }
    if trimmed.chars().count() > MAX_REASON_LEN {
        return Err(AppError::bad_request(format!(
            "Alasan pembatalan maksimal {MAX_REASON_LEN} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub fn assert_active_cash_account(
    account: Option<CashAccountRow>,
    label: &str,
) -> Result<CashAccountRow, AppError> {
    let acc = account.ok_or_else(|| AppError::not_found(format!("{label} tidak ditemukan")))?;
    if !acc.is_active {
        return Err(AppError::bad_request(format!("{label} tidak aktif")));
    }
    Ok(acc)
}

pub fn assert_active_fund(fund: Option<FundRow>, label: &str) -> Result<FundRow, AppError> {
    let f = fund.ok_or_else(|| AppError::not_found(format!("{label} tidak ditemukan")))?;
    if !f.is_active {
        return Err(AppError::bad_request(format!("{label} tidak aktif")));
    }
    Ok(f)
}

pub fn assert_operational_funds_for_transfer(
    from_fund: Option<FundRow>,
    to_fund: Option<FundRow>,
) -> Result<(FundRow, FundRow), AppError> {
    let from = from_fund.ok_or_else(|| AppError::not_found("Dana asal tidak ditemukan"))?;
    let to = to_fund.ok_or_else(|| AppError::not_found("Dana tujuan tidak ditemukan"))?;
    if from.kind == FundKind::Savings || to.kind == FundKind::Savings {
        return Err(AppError::conflict(
            "SAVINGS_TRANSFER_FORBIDDEN",
            "Transfer antar dana tidak boleh melibatkan dana tabungan (SAVINGS)",
        ));
    }
    if !from.is_active {
        return Err(AppError::bad_request("Dana asal tidak aktif"));
    }
    if !to.is_active {
        return Err(AppError::bad_request("Dana tujuan tidak aktif"));
    }
    Ok((from, to))
}

pub fn assert_posted_transfer_voidable(
    status: TransferStatus,
    journal_entry_id: Option<Uuid>,
) -> Result<Uuid, AppError> {
    match (status, journal_entry_id) {
        (TransferStatus::Posted, Some(id)) => Ok(id),
        _ => Err(AppError::Conflict {
            code: None,
            message: "Hanya transfer berstatus POSTED yang dapat dibatalkan".to_owned(),
        }),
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
        .ok_or_else(|| AppError::not_found(format!("Akun aset neto {code} tidak ditemukan")))?;
    if !acc.is_active || !acc.is_posting {
        return Err(AppError::bad_request(format!(
            "Akun aset neto {code} harus aktif dan bertipe posting"
        )));
    }
    Ok(acc)
}
