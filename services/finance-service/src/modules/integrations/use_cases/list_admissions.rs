use std::collections::HashMap;

use platform_core::error::AppError;

use crate::modules::integrations::domain::admission::{
    ADMISSION_QUEUE_STATUSES, admission_source_ref, build_admission_payment_queue,
    validate_admission_queue_limit,
};
use crate::modules::integrations::dto::{
    AdmissionPaymentIntegrationItemDto, ListAdmissionPaymentsQuery,
};
use crate::modules::integrations::repo::find_posted_by_source_refs;
use crate::platform::admission_payments::AdmissionPaymentsQuery;
use crate::shared::enums::JournalSourceType;
use crate::state::FinanceState;

pub(in crate::modules::integrations) async fn execute(
    state: &FinanceState,
    query: ListAdmissionPaymentsQuery,
) -> Result<Vec<AdmissionPaymentIntegrationItemDto>, AppError> {
    let limit = validate_admission_queue_limit(query.limit)?;
    let payments = state
        .admission_payments
        .list_payments(&AdmissionPaymentsQuery {
            statuses: ADMISSION_QUEUE_STATUSES.to_vec(),
            limit: Some(limit),
        })
        .await?;

    let source_refs: Vec<String> = payments
        .iter()
        .filter(|payment| payment.amount > 0)
        .map(|payment| admission_source_ref(payment.payment_id))
        .collect();
    let posted_entries = find_posted_by_source_refs(
        &state.pool,
        JournalSourceType::AdmissionImport,
        &source_refs,
    )
    .await?;
    let posted_by_ref: HashMap<_, _> = posted_entries
        .into_iter()
        .map(|entry| (entry.source_ref.clone(), entry))
        .collect();

    Ok(build_admission_payment_queue(&payments, &posted_by_ref)
        .into_iter()
        .map(AdmissionPaymentIntegrationItemDto::from)
        .collect())
}
