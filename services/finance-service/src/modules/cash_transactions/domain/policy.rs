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
        return Err(AppError::bad_request("Deskripsi transaksi wajib diisi"));
    }
    if trimmed.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(AppError::bad_request(format!(
            "Deskripsi transaksi maksimal {MAX_DESCRIPTION_LEN} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub fn normalize_counterparty(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_COUNTERPARTY_LEN {
        return Err(AppError::bad_request(format!(
            "Pihak terkait maksimal {MAX_COUNTERPARTY_LEN} karakter"
        )));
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
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    if trimmed.chars().count() > MAX_REASON_LEN {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {MAX_REASON_LEN} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_cash_tx_refs(input: CashTxRefsInput<'_>) -> Result<ValidatedCashTxRefs, AppError> {
    let description = normalize_description(input.description)?;
    assert_positive_rupiah(input.amount, "amount")?;
    let counterparty = normalize_counterparty(input.counterparty)?;

    let cash_account = input
        .cash_account
        .ok_or_else(|| AppError::not_found("Akun kas tidak ditemukan"))?;
    if !cash_account.is_active {
        return Err(AppError::bad_request("Akun kas tidak aktif"));
    }
    let fund = input
        .fund
        .ok_or_else(|| AppError::not_found("Dana tidak ditemukan"))?;
    if fund.kind == FundKind::Savings {
        return Err(AppError::conflict(
            "SAVINGS_TRANSFER_FORBIDDEN",
            "Transaksi kas harian tidak boleh menggunakan dana tabungan (SAVINGS)",
        ));
    }
    if !fund.is_active {
        return Err(AppError::bad_request("Dana tidak aktif"));
    }
    let category = input
        .category
        .ok_or_else(|| AppError::not_found("Kategori transaksi tidak ditemukan"))?;
    if category.fund_id != fund.id {
        return Err(AppError::bad_request(
            "Kategori transaksi tidak sesuai dengan dana yang dipilih",
        ));
    }
    if !category.is_active {
        return Err(AppError::bad_request("Kategori transaksi tidak aktif"));
    }
    if category.direction != input.direction {
        return Err(AppError::bad_request(
            "Arah kategori transaksi tidak sesuai dengan arah transaksi",
        ));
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
