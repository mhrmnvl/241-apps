use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::BillIssuanceItemDraft;
use crate::modules::funds::FundRow;
use crate::modules::ledger::PostJournalLineInput;
use crate::shared::enums::{FundKind, FundRestriction};

#[derive(Debug, Clone, Copy)]
pub struct NetAssetAccountIds {
    pub unrestricted_id: Option<Uuid>,
    pub restricted_id: Option<Uuid>,
}

pub struct BillIssueJournalInput<'a> {
    pub bill_number: &'a str,
    pub payer_name_snapshot: &'a str,
    pub is_opening_balance: bool,
    pub items: &'a [BillIssuanceItemDraft],
    pub funds_by_id: &'a HashMap<Uuid, FundRow>,
    pub net_asset_ids: NetAssetAccountIds,
}

pub struct BillAdjustmentJournalInput<'a> {
    pub bill_number: &'a str,
    pub adjustment_coa_id: Uuid,
    pub receivable_coa_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub amount: i64,
    pub reason: &'a str,
}

pub fn build_bill_issue_journal_lines(
    input: &BillIssueJournalInput<'_>,
) -> Result<Vec<PostJournalLineInput>, AppError> {
    let mut lines = Vec::with_capacity(input.items.len() * 2);
    for item in input.items {
        let fund = input
            .funds_by_id
            .get(&item.fund_id)
            .ok_or_else(|| AppError::not_found(format!("Dana {} tidak ditemukan", item.fund_id)))?;
        if fund.kind == FundKind::Savings {
            return Err(AppError::bad_request_code(
                "INVALID_FEE_CONFIGURATION",
                "Tagihan tidak boleh menggunakan dana TABUNGAN",
            ));
        }
        lines.push(PostJournalLineInput {
            account_id: item.receivable_coa_id,
            fund_id: Some(item.fund_id),
            category_id: None,
            debit: item.amount,
            credit: 0,
            memo: Some(format!("{} - {}", input.bill_number, item.description)),
        });
        let credit_line = build_issue_credit_line(
            item,
            fund.restriction,
            input.is_opening_balance,
            input.net_asset_ids,
            input.payer_name_snapshot,
        )?;
        lines.push(credit_line);
    }
    Ok(lines)
}

fn build_issue_credit_line(
    item: &BillIssuanceItemDraft,
    restriction: FundRestriction,
    is_opening_balance: bool,
    net_asset_ids: NetAssetAccountIds,
    payer_name: &str,
) -> Result<PostJournalLineInput, AppError> {
    let memo = Some(format!("{payer_name} - {}", item.description));
    if is_opening_balance {
        let net_asset_id = match restriction {
            FundRestriction::Restricted => net_asset_ids.restricted_id,
            FundRestriction::Unrestricted => net_asset_ids.unrestricted_id,
        }
        .ok_or_else(|| {
            AppError::not_found(format!(
                "Akun sistem aset neto untuk {} tidak ditemukan",
                restriction.as_str()
            ))
        })?;
        return Ok(PostJournalLineInput {
            account_id: net_asset_id,
            fund_id: Some(item.fund_id),
            category_id: None,
            debit: 0,
            credit: item.amount,
            memo,
        });
    }
    Ok(PostJournalLineInput {
        account_id: item.revenue_coa_id,
        fund_id: Some(item.fund_id),
        category_id: Some(item.category_id),
        debit: 0,
        credit: item.amount,
        memo,
    })
}

#[must_use]
pub fn build_bill_adjustment_journal_lines(
    input: &BillAdjustmentJournalInput<'_>,
) -> Vec<PostJournalLineInput> {
    vec![
        PostJournalLineInput {
            account_id: input.adjustment_coa_id,
            fund_id: Some(input.fund_id),
            category_id: Some(input.category_id),
            debit: input.amount,
            credit: 0,
            memo: Some(input.reason.to_owned()),
        },
        PostJournalLineInput {
            account_id: input.receivable_coa_id,
            fund_id: Some(input.fund_id),
            category_id: None,
            debit: 0,
            credit: input.amount,
            memo: Some(input.bill_number.to_owned()),
        },
    ]
}
