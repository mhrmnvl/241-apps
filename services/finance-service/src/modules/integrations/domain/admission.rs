use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use platform_core::error::AppError;
use uuid::Uuid;

use super::{AdmissionPaymentQueueItem, PostedIntegrationJournalRef};
use crate::modules::cash_accounts::CashAccountRow;
use crate::modules::funds::{CategoryRow, FundRow};
use crate::modules::ledger::PostJournalLineInput;
use crate::platform::admission_payments::{AdmissionPaymentRef, AdmissionPaymentStatus};
use crate::shared::enums::CategoryDirection;

pub const ADMISSION_SOURCE_REF_PREFIX: &str = "ADMISSION_PAYMENT:";
pub const PPDB_FUND_CODE: &str = "PPDB";
pub const DEFAULT_PPDB_CATEGORY_CODES: [&str; 2] = ["PENDAFTARAN_PPDB", "PPDB_PENDAFTARAN"];
pub const DEFAULT_ADMISSION_QUEUE_LIMIT: i64 = 200;
pub const ADMISSION_FETCH_LIMIT: i64 = 1000;
pub const ADMISSION_QUEUE_STATUSES: [AdmissionPaymentStatus; 3] = [
    AdmissionPaymentStatus::Verified,
    AdmissionPaymentStatus::Pending,
    AdmissionPaymentStatus::Rejected,
];

#[must_use]
pub fn admission_source_ref(payment_id: Uuid) -> String {
    format!("{ADMISSION_SOURCE_REF_PREFIX}{payment_id}")
}

pub fn validate_admission_queue_limit(limit: Option<i64>) -> Result<i64, AppError> {
    let resolved = limit.unwrap_or(DEFAULT_ADMISSION_QUEUE_LIMIT);
    if !(1..=ADMISSION_FETCH_LIMIT).contains(&resolved) {
        return Err(AppError::bad_request(format!(
            "Parameter limit harus antara 1 dan {ADMISSION_FETCH_LIMIT}"
        )));
    }
    Ok(resolved)
}

#[must_use]
pub fn build_admission_payment_queue<S: BuildHasher>(
    payments: &[AdmissionPaymentRef],
    posted_by_source_ref: &HashMap<String, PostedIntegrationJournalRef, S>,
) -> Vec<AdmissionPaymentQueueItem> {
    let mut items = Vec::new();
    for payment in payments {
        if payment.amount <= 0 {
            continue;
        }
        let posted = posted_by_source_ref.get(&admission_source_ref(payment.payment_id));
        if payment.status != AdmissionPaymentStatus::Verified && posted.is_none() {
            continue;
        }
        items.push(AdmissionPaymentQueueItem {
            payment_id: payment.payment_id,
            application_id: payment.application_id,
            registration_number: payment.registration_number.clone(),
            applicant_name: payment.applicant_name.clone(),
            wave_name: payment.wave_name.clone(),
            amount: payment.amount,
            status: payment.status,
            transfer_date: payment.transfer_date.clone(),
            verified_at: payment.verified_at.clone(),
            bank_account: payment.bank_account.clone(),
            imported_journal_id: posted.map(|entry| entry.id),
            imported_entry_number: posted.map(|entry| entry.entry_number.clone()),
            status_mismatch: posted.is_some() && payment.status != AdmissionPaymentStatus::Verified,
        });
    }
    items
}

pub fn assert_unique_non_empty_payment_ids(payment_ids: &[Uuid]) -> Result<(), AppError> {
    if payment_ids.is_empty() {
        return Err(AppError::bad_request_code(
            "INVALID_ADMISSION_PAYMENT",
            "Minimal satu paymentId wajib diisi",
        ));
    }
    let mut seen = HashSet::with_capacity(payment_ids.len());
    for &payment_id in payment_ids {
        if !seen.insert(payment_id) {
            return Err(AppError::bad_request_code(
                "INVALID_ADMISSION_PAYMENT",
                "paymentIds tidak boleh duplikat",
            ));
        }
    }
    Ok(())
}

pub fn validate_admission_payment_selection<'a, S: BuildHasher>(
    payment_ids: &[Uuid],
    payments_by_id: &'a HashMap<Uuid, AdmissionPaymentRef, S>,
) -> Result<Vec<&'a AdmissionPaymentRef>, AppError> {
    assert_unique_non_empty_payment_ids(payment_ids)?;
    let mut resolved = Vec::with_capacity(payment_ids.len());
    for &payment_id in payment_ids {
        let payment = payments_by_id.get(&payment_id).ok_or_else(|| {
            AppError::not_found(format!("Pembayaran PPDB {payment_id} tidak ditemukan"))
        })?;
        if payment.amount <= 0 {
            return Err(AppError::bad_request_code(
                "INVALID_ADMISSION_PAYMENT",
                format!("Nominal pembayaran PPDB {payment_id} harus lebih besar dari nol"),
            ));
        }
        if payment.status != AdmissionPaymentStatus::Verified {
            return Err(AppError::bad_request_code(
                "INVALID_ADMISSION_PAYMENT",
                format!("Pembayaran PPDB {payment_id} harus berstatus VERIFIED"),
            ));
        }
        resolved.push(payment);
    }
    Ok(resolved)
}

pub fn validate_admission_posting_targets(
    cash_account: Option<CashAccountRow>,
    ppdb_fund: Option<FundRow>,
) -> Result<(CashAccountRow, FundRow), AppError> {
    let cash_account =
        cash_account.ok_or_else(|| AppError::not_found("Akun kas tidak ditemukan"))?;
    if !cash_account.is_active {
        return Err(AppError::bad_request("Akun kas tidak aktif"));
    }
    let ppdb_fund = ppdb_fund.ok_or_else(|| AppError::not_found("Dana PPDB tidak ditemukan"))?;
    if !ppdb_fund.is_active {
        return Err(AppError::bad_request("Dana PPDB tidak aktif"));
    }
    Ok((cash_account, ppdb_fund))
}

pub fn pick_default_ppdb_inflow_category(
    categories: &[CategoryRow],
    ppdb_fund_id: Uuid,
) -> Result<CategoryRow, AppError> {
    let candidates: Vec<&CategoryRow> = categories
        .iter()
        .filter(|cat| {
            cat.fund_id == ppdb_fund_id
                && cat.direction == CategoryDirection::Inflow
                && cat.is_active
        })
        .collect();
    for preferred in DEFAULT_PPDB_CATEGORY_CODES {
        if let Some(found) = candidates.iter().find(|cat| cat.code == preferred) {
            return Ok((*found).clone());
        }
    }
    candidates
        .first()
        .map(|cat| (*cat).clone())
        .ok_or_else(|| AppError::not_found("Kategori pemasukan PPDB default tidak ditemukan"))
}

#[must_use]
pub fn build_admission_import_journal_lines(
    cash_coa_account_id: Uuid,
    revenue_coa_account_id: Uuid,
    ppdb_fund_id: Uuid,
    ppdb_category_id: Uuid,
    payment: &AdmissionPaymentRef,
) -> Vec<PostJournalLineInput> {
    let memo = format!(
        "{} - {} ({})",
        payment.registration_number, payment.applicant_name, payment.wave_name
    );
    vec![
        PostJournalLineInput {
            account_id: cash_coa_account_id,
            fund_id: Some(ppdb_fund_id),
            category_id: None,
            debit: payment.amount,
            credit: 0,
            memo: Some(memo.clone()),
        },
        PostJournalLineInput {
            account_id: revenue_coa_account_id,
            fund_id: Some(ppdb_fund_id),
            category_id: Some(ppdb_category_id),
            debit: 0,
            credit: payment.amount,
            memo: Some(memo),
        },
    ]
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::*;
    use crate::shared::enums::CategoryScope;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn make_payment(id: Uuid, amount: i64, status: AdmissionPaymentStatus) -> AdmissionPaymentRef {
        AdmissionPaymentRef {
            payment_id: id,
            application_id: Uuid::new_v4(),
            registration_number: "PPDB-2026-001".to_owned(),
            applicant_name: "Calon Santri".to_owned(),
            wave_name: "Gelombang 1".to_owned(),
            amount,
            status,
            transfer_date: None,
            verified_at: None,
            bank_account: None,
        }
    }

    #[test]
    fn queue_filters_zero_and_unimported_non_verified_while_marking_mismatch() {
        let p_ok = Uuid::new_v4();
        let p_zero = Uuid::new_v4();
        let p_pending = Uuid::new_v4();
        let p_rejected_imported = Uuid::new_v4();
        let j_id = Uuid::new_v4();

        let payments = vec![
            make_payment(p_ok, 200_000, AdmissionPaymentStatus::Verified),
            make_payment(p_zero, 0, AdmissionPaymentStatus::Verified),
            make_payment(p_pending, 200_000, AdmissionPaymentStatus::Pending),
            make_payment(
                p_rejected_imported,
                200_000,
                AdmissionPaymentStatus::Rejected,
            ),
        ];
        let mut posted = HashMap::new();
        posted.insert(
            admission_source_ref(p_rejected_imported),
            PostedIntegrationJournalRef {
                id: j_id,
                entry_number: "KM-202612-0001".to_owned(),
                source_id: Some(p_rejected_imported),
                source_ref: admission_source_ref(p_rejected_imported),
                cash_net_outflow: -200_000,
            },
        );
        let queue = build_admission_payment_queue(&payments, &posted);
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[0].payment_id, p_ok);
        assert!(!queue[0].status_mismatch);
        assert_eq!(queue[1].payment_id, p_rejected_imported);
        assert_eq!(queue[1].imported_journal_id, Some(j_id));
        assert!(queue[1].status_mismatch);
    }

    #[test]
    fn picks_preferred_ppdb_category_and_validates_selection() -> TestResult {
        let fund_id = Uuid::new_v4();
        let now = Timestamp::now();
        let gedung = CategoryRow {
            id: Uuid::new_v4(),
            fund_id,
            code: "GEDUNG_PPDB".to_owned(),
            name: "Gedung".to_owned(),
            direction: CategoryDirection::Inflow,
            scope: CategoryScope::General,
            coa_account_id: Uuid::new_v4(),
            is_active: true,
            created_at: now,
            updated_at: now,
        };
        let daftar = CategoryRow {
            id: Uuid::new_v4(),
            code: "PENDAFTARAN_PPDB".to_owned(),
            ..gedung.clone()
        };
        let picked = pick_default_ppdb_inflow_category(&[gedung, daftar.clone()], fund_id)?;
        assert_eq!(picked.id, daftar.id);

        let p1 = Uuid::new_v4();
        let p_zero = Uuid::new_v4();
        let mut map = HashMap::new();
        map.insert(
            p1,
            make_payment(p1, 100_000, AdmissionPaymentStatus::Verified),
        );
        map.insert(
            p_zero,
            make_payment(p_zero, 0, AdmissionPaymentStatus::Verified),
        );
        assert!(validate_admission_payment_selection(&[], &map).is_err());
        assert!(validate_admission_payment_selection(&[p1, p1], &map).is_err());
        assert!(validate_admission_payment_selection(&[p_zero], &map).is_err());
        assert_eq!(validate_admission_payment_selection(&[p1], &map)?.len(), 1);
        Ok(())
    }
}
