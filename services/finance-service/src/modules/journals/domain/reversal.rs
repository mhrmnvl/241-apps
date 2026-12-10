use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::enums::JournalSourceType;

pub fn resolve_subledger_void_endpoint(
    source_type: JournalSourceType,
    source_id: Option<Uuid>,
    entry_number: &str,
) -> Option<&'static str> {
    match source_type {
        JournalSourceType::CashInflow | JournalSourceType::CashOutflow => {
            Some("/finance-transactions/:id/void")
        }
        JournalSourceType::CashTransfer => Some("/finance-cash-transfers/:id/void"),
        JournalSourceType::FundTransfer => Some("/finance-fund-transfers/:id/void"),
        JournalSourceType::BillIssue
        | JournalSourceType::BillWaiver
        | JournalSourceType::BillWriteoff => Some("/finance-bills/:id/void"),
        JournalSourceType::BillPayment => Some("/finance-payments/:id/void"),
        JournalSourceType::SavingsDeposit | JournalSourceType::SavingsWithdrawal => {
            Some("/finance-savings/transactions/:id/void")
        }
        JournalSourceType::OpeningBalance if source_id.is_some() => {
            if entry_number.starts_with("TAB-") {
                Some("/finance-savings/transactions/:id/void")
            } else {
                Some("/finance-bills/:id/void")
            }
        }
        JournalSourceType::OpeningBalance
        | JournalSourceType::AdmissionImport
        | JournalSourceType::PayrollImport
        | JournalSourceType::ManualAdjustment
        | JournalSourceType::Reversal => None,
    }
}

pub fn assert_directly_reversible(
    source_type: JournalSourceType,
    source_id: Option<Uuid>,
    entry_number: &str,
) -> Result<(), AppError> {
    if let Some(endpoint) = resolve_subledger_void_endpoint(source_type, source_id, entry_number) {
        return Err(AppError::Conflict {
            code: None,
            message: format!(
                "Jurnal dari {} tidak dapat dibalik langsung; gunakan {endpoint}",
                source_type.as_str()
            ),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn subledger_direct_reverse_blocks_all_10_source_types() -> TestResult {
        let blocked = [
            (
                JournalSourceType::CashInflow,
                "/finance-transactions/:id/void",
            ),
            (
                JournalSourceType::CashOutflow,
                "/finance-transactions/:id/void",
            ),
            (
                JournalSourceType::CashTransfer,
                "/finance-cash-transfers/:id/void",
            ),
            (
                JournalSourceType::FundTransfer,
                "/finance-fund-transfers/:id/void",
            ),
            (JournalSourceType::BillIssue, "/finance-bills/:id/void"),
            (JournalSourceType::BillPayment, "/finance-payments/:id/void"),
            (JournalSourceType::BillWaiver, "/finance-bills/:id/void"),
            (JournalSourceType::BillWriteoff, "/finance-bills/:id/void"),
            (
                JournalSourceType::SavingsDeposit,
                "/finance-savings/transactions/:id/void",
            ),
            (
                JournalSourceType::SavingsWithdrawal,
                "/finance-savings/transactions/:id/void",
            ),
        ];
        for (src, expected_ep) in blocked {
            assert_eq!(
                resolve_subledger_void_endpoint(src, None, "JU-202612-0001"),
                Some(expected_ep)
            );
            let err = assert_directly_reversible(src, None, "JU-202612-0001")
                .err()
                .ok_or("expected blocked")?;
            assert_eq!(err.status_code(), StatusCode::CONFLICT);
        }
        Ok(())
    }

    #[test]
    fn subledger_direct_reverse_blocks_linked_opening_and_allows_standalone() -> TestResult {
        let sid = Some(Uuid::new_v4());
        assert_eq!(
            resolve_subledger_void_endpoint(
                JournalSourceType::OpeningBalance,
                sid,
                "TAB-202612-0001"
            ),
            Some("/finance-savings/transactions/:id/void")
        );
        assert_eq!(
            resolve_subledger_void_endpoint(
                JournalSourceType::OpeningBalance,
                sid,
                "INV-202612-0001"
            ),
            Some("/finance-bills/:id/void")
        );
        for allowed in [
            JournalSourceType::OpeningBalance,
            JournalSourceType::ManualAdjustment,
            JournalSourceType::AdmissionImport,
            JournalSourceType::PayrollImport,
        ] {
            assert_directly_reversible(allowed, None, "JU-202612-0001")?;
        }
        Ok(())
    }
}
