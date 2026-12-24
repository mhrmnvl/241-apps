use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use super::{CashierDepositSourceRef, DepositCandidateSourceRow};
use crate::shared::enums::{
    CashAccountType, CashierDepositSourceType, CategoryDirection, PaymentMethod, SavingsTxType,
};

pub(crate) fn normalize_deposit_items(
    items: &[CashierDepositSourceRef],
) -> Result<Vec<CashierDepositSourceRef>, AppError> {
    let mut seen = HashSet::with_capacity(items.len());
    let mut unique = Vec::with_capacity(items.len());
    for item in items {
        if seen.insert(*item) {
            unique.push(*item);
        }
    }
    if unique.is_empty() {
        return Err(AppError::bad_request("NO_CASH_RECEIPT_SELECTED"));
    }
    Ok(unique)
}

pub(crate) fn validate_deposit_candidate_sources(
    requested: &[CashierDepositSourceRef],
    candidates: &[DepositCandidateSourceRow],
    allowed_deposit_id: Option<Uuid>,
) -> Result<Vec<DepositCandidateSourceRow>, AppError> {
    let by_key: HashMap<CashierDepositSourceRef, &DepositCandidateSourceRow> = candidates
        .iter()
        .map(|c| {
            (
                CashierDepositSourceRef {
                    source_type: c.source_type,
                    source_id: c.source_id,
                },
                c,
            )
        })
        .collect();

    let mut resolved = Vec::with_capacity(requested.len());
    for item in requested {
        let candidate = *by_key
            .get(item)
            .ok_or_else(|| AppError::not_found("CASH_RECEIPT_NOT_FOUND"))?;
        validate_single_candidate(candidate, allowed_deposit_id)?;
        resolved.push(candidate.clone());
    }
    Ok(resolved)
}

fn validate_single_candidate(
    candidate: &DepositCandidateSourceRow,
    allowed_deposit_id: Option<Uuid>,
) -> Result<(), AppError> {
    match candidate.source_type {
        CashierDepositSourceType::BillPayment => validate_bill_payment_candidate(candidate)?,
        CashierDepositSourceType::SavingsDeposit => validate_savings_candidate(candidate)?,
        CashierDepositSourceType::CashInflow => validate_cash_inflow_candidate(candidate)?,
    }
    if let Some(active_id) = candidate.active_deposit_id
        && Some(active_id) != allowed_deposit_id
    {
        return Err(AppError::conflict("RECEIPT_ALREADY_DEPOSITED")
            .with("documentNumber", &candidate.document_number));
    }
    Ok(())
}

fn validate_bill_payment_candidate(c: &DepositCandidateSourceRow) -> Result<(), AppError> {
    if c.source_status != "POSTED" {
        return Err(AppError::conflict("RECEIPT_NOT_DEPOSITABLE")
            .with("documentNumber", &c.document_number)
            .with("status", &c.source_status));
    }
    if c.payment_method != Some(PaymentMethod::Cash) || c.cash_account_type != CashAccountType::Cash
    {
        return Err(
            AppError::conflict("RECEIPT_NOT_CASH").with("documentNumber", &c.document_number)
        );
    }
    Ok(())
}

fn validate_savings_candidate(c: &DepositCandidateSourceRow) -> Result<(), AppError> {
    if c.source_status != "POSTED" {
        return Err(AppError::conflict("RECEIPT_NOT_DEPOSITABLE")
            .with("documentNumber", &c.document_number)
            .with("status", &c.source_status));
    }
    if c.savings_type != Some(SavingsTxType::Deposit) {
        return Err(AppError::conflict("SAVINGS_TX_NOT_A_DEPOSIT")
            .with("documentNumber", &c.document_number));
    }
    if c.cash_account_type != CashAccountType::Cash {
        return Err(
            AppError::conflict("RECEIPT_NOT_CASH").with("documentNumber", &c.document_number)
        );
    }
    Ok(())
}

fn validate_cash_inflow_candidate(c: &DepositCandidateSourceRow) -> Result<(), AppError> {
    if c.source_status != "APPROVED" {
        return Err(AppError::conflict("RECEIPT_NOT_DEPOSITABLE")
            .with("documentNumber", &c.document_number)
            .with("status", &c.source_status));
    }
    if c.cash_direction != Some(CategoryDirection::Inflow) {
        return Err(AppError::conflict("CASH_TRANSACTION_NOT_INFLOW")
            .with("documentNumber", &c.document_number));
    }
    if c.cash_account_type != CashAccountType::Cash {
        return Err(
            AppError::conflict("RECEIPT_NOT_CASH").with("documentNumber", &c.document_number)
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn sample_candidate(
        source_type: CashierDepositSourceType,
        source_id: Uuid,
    ) -> DepositCandidateSourceRow {
        match source_type {
            CashierDepositSourceType::BillPayment => DepositCandidateSourceRow {
                source_type,
                source_id,
                document_number: "KWT-202612-0001".to_owned(),
                source_status: "POSTED".to_owned(),
                cash_account_type: CashAccountType::Cash,
                payment_method: Some(PaymentMethod::Cash),
                savings_type: None,
                cash_direction: None,
                amount: 150_000,
                active_deposit_id: None,
            },
            CashierDepositSourceType::SavingsDeposit => DepositCandidateSourceRow {
                source_type,
                source_id,
                document_number: "TAB-202612-0001".to_owned(),
                source_status: "POSTED".to_owned(),
                cash_account_type: CashAccountType::Cash,
                payment_method: None,
                savings_type: Some(SavingsTxType::Deposit),
                cash_direction: None,
                amount: 75_000,
                active_deposit_id: None,
            },
            CashierDepositSourceType::CashInflow => DepositCandidateSourceRow {
                source_type,
                source_id,
                document_number: "KM-202612-0001".to_owned(),
                source_status: "APPROVED".to_owned(),
                cash_account_type: CashAccountType::Cash,
                payment_method: None,
                savings_type: None,
                cash_direction: Some(CategoryDirection::Inflow),
                amount: 50_000,
                active_deposit_id: None,
            },
        }
    }

    #[test]
    fn normalizes_and_deduplicates_items_and_rejects_empty() -> TestResult {
        assert!(normalize_deposit_items(&[]).is_err());
        let id = Uuid::new_v4();
        let item = CashierDepositSourceRef {
            source_type: CashierDepositSourceType::BillPayment,
            source_id: id,
        };
        assert_eq!(normalize_deposit_items(&[item, item])?.len(), 1);
        Ok(())
    }

    #[test]
    fn validates_all_three_sources_and_blocks_opening_balance_or_claimed() -> TestResult {
        let (p_id, s_id, c_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let refs = vec![
            CashierDepositSourceRef {
                source_type: CashierDepositSourceType::BillPayment,
                source_id: p_id,
            },
            CashierDepositSourceRef {
                source_type: CashierDepositSourceType::SavingsDeposit,
                source_id: s_id,
            },
            CashierDepositSourceRef {
                source_type: CashierDepositSourceType::CashInflow,
                source_id: c_id,
            },
        ];
        let cands = vec![
            sample_candidate(CashierDepositSourceType::BillPayment, p_id),
            sample_candidate(CashierDepositSourceType::SavingsDeposit, s_id),
            sample_candidate(CashierDepositSourceType::CashInflow, c_id),
        ];
        assert_eq!(
            validate_deposit_candidate_sources(&refs, &cands, None)?.len(),
            3
        );

        let mut opening = sample_candidate(CashierDepositSourceType::SavingsDeposit, s_id);
        opening.savings_type = Some(SavingsTxType::OpeningBalance);
        let err = validate_deposit_candidate_sources(&[refs[1]], &[opening], None)
            .err()
            .ok_or("expected conflict for opening balance")?;
        assert_eq!(err.status_code(), StatusCode::CONFLICT);

        let dep_id = Uuid::new_v4();
        let mut claimed = sample_candidate(CashierDepositSourceType::BillPayment, p_id);
        claimed.active_deposit_id = Some(dep_id);
        assert!(
            validate_deposit_candidate_sources(&[refs[0]], &[claimed.clone()], Some(dep_id))
                .is_ok()
        );
        assert!(validate_deposit_candidate_sources(&[refs[0]], &[claimed], None).is_err());
        Ok(())
    }
}
