use std::collections::HashMap;

use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{map_duplicate_source_ref, write_integration_audit};
use crate::modules::cash_accounts::find_cash_account_by_id_tx;
use crate::modules::funds::{find_fund_by_code_tx, list_active_categories_by_fund_ids_tx};
use crate::modules::integrations::domain::PostAdmissionPaymentsResult;
use crate::modules::integrations::domain::admission::{
    ADMISSION_FETCH_LIMIT, ADMISSION_QUEUE_STATUSES, PPDB_FUND_CODE, admission_source_ref,
    assert_unique_non_empty_payment_ids, build_admission_import_journal_lines,
    pick_default_ppdb_inflow_category, validate_admission_payment_selection,
    validate_admission_posting_targets,
};
use crate::modules::integrations::domain::payroll::sum_i64_checked;
use crate::modules::integrations::dto::{
    PostAdmissionPaymentsRequest, PostAdmissionPaymentsResponseDto,
};
use crate::modules::ledger::{BalanceCheckMode, PostJournalInput, PostedJournal, post_journal_tx};
use crate::platform::admission_payments::{AdmissionPaymentRef, AdmissionPaymentsQuery};
use crate::shared::enums::{DocPrefix, JournalSourceType};
use crate::state::FinanceState;

pub(in crate::modules::integrations) async fn execute(
    state: &FinanceState,
    req: PostAdmissionPaymentsRequest,
    actor_id: Uuid,
) -> Result<PostAdmissionPaymentsResponseDto, AppError> {
    assert_unique_non_empty_payment_ids(&req.payment_ids)?;
    let upstream = state
        .admission_payments
        .list_payments(&AdmissionPaymentsQuery {
            statuses: ADMISSION_QUEUE_STATUSES.to_vec(),
            limit: Some(ADMISSION_FETCH_LIMIT),
        })
        .await?;
    let by_id: HashMap<Uuid, AdmissionPaymentRef> = upstream
        .into_iter()
        .map(|payment| (payment.payment_id, payment))
        .collect();
    let selected = validate_admission_payment_selection(&req.payment_ids, &by_id)?;
    let total_amount = sum_i64_checked(selected.iter().map(|payment| payment.amount))?;

    let entries = post_selected_tx(state, &req, &selected, actor_id).await?;
    let result = PostAdmissionPaymentsResult {
        imported_count: entries.len(),
        total_amount,
        entries,
    };
    let entry_ids: Vec<Uuid> = result.entries.iter().map(|entry| entry.id).collect();
    write_integration_audit(
        state,
        actor_id,
        entry_ids.first().copied(),
        json!({
            "type": "ADMISSION_IMPORT",
            "paymentIds": req.payment_ids,
            "importedCount": result.imported_count,
            "totalAmount": result.total_amount,
            "cashAccountId": req.cash_account_id,
            "transactionDate": req.transaction_date.to_string(),
            "journalEntryIds": entry_ids,
        }),
    )
    .await;
    Ok(PostAdmissionPaymentsResponseDto::from(result))
}

async fn post_selected_tx(
    state: &FinanceState,
    req: &PostAdmissionPaymentsRequest,
    selected: &[&AdmissionPaymentRef],
    actor_id: Uuid,
) -> Result<Vec<PostedJournal>, AppError> {
    let mut tx = state.pool.begin().await?;
    let cash_account = find_cash_account_by_id_tx(&mut *tx, req.cash_account_id).await?;
    let ppdb_fund = find_fund_by_code_tx(&mut *tx, PPDB_FUND_CODE).await?;
    let (cash_account, ppdb_fund) = validate_admission_posting_targets(cash_account, ppdb_fund)?;
    let categories = list_active_categories_by_fund_ids_tx(&mut *tx, &[ppdb_fund.id]).await?;
    let ppdb_category = pick_default_ppdb_inflow_category(&categories, ppdb_fund.id)?;

    let mut entries = Vec::with_capacity(selected.len());
    for payment in selected {
        let lines = build_admission_import_journal_lines(
            cash_account.coa_account_id,
            ppdb_category.coa_account_id,
            ppdb_fund.id,
            ppdb_category.id,
            payment,
        );
        let entry = post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: req.transaction_date,
                description: format!(
                    "Penerimaan PPDB {} - {}",
                    payment.registration_number, payment.applicant_name
                ),
                source_type: JournalSourceType::AdmissionImport,
                source_id: Some(payment.payment_id),
                source_ref: Some(admission_source_ref(payment.payment_id)),
                created_by: actor_id,
                entry_number: None,
                doc_prefix: Some(DocPrefix::Km),
                lines,
                check_balances: BalanceCheckMode::None,
            },
        )
        .await
        .map_err(|err| {
            map_duplicate_source_ref(
                err,
                format!(
                    "Pembayaran PPDB {} sudah diimpor sebelumnya",
                    payment.payment_id
                ),
            )
        })?;
        entries.push(entry);
    }
    tx.commit().await?;
    Ok(entries)
}
