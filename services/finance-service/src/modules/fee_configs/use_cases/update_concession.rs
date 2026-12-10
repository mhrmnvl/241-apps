use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::write_concession_audit;
use crate::modules::fee_configs::domain::{
    MAX_REASON_LEN, assert_valid_concession_rule, validate_required_text,
};
use crate::modules::fee_configs::dto::{
    StudentFeeConcessionDto, UpdateStudentFeeConcessionRequest,
};
use crate::modules::fee_configs::repo::concession_repo::{
    UpdateConcessionRepoInput, find_concession_by_id, update_concession,
};
use crate::state::FinanceState;

pub(in crate::modules::fee_configs) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: UpdateStudentFeeConcessionRequest,
    actor_id: Uuid,
) -> Result<StudentFeeConcessionDto, AppError> {
    let existing = find_concession_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Potongan biaya santri tidak ditemukan"))?;

    let reason = match req.reason.as_deref() {
        Some(raw) => validate_required_text(raw, "Alasan potongan", MAX_REASON_LEN)?,
        None => existing.reason,
    };
    let discount_type = req.discount_type.unwrap_or(existing.discount_type);
    let discount_value = req.discount_value.unwrap_or(existing.discount_value);
    let effective_from = req.effective_from.unwrap_or(existing.effective_from);
    let effective_to = match req.effective_to {
        PatchField::Unchanged => existing.effective_to,
        PatchField::Clear => None,
        PatchField::Set(date) => Some(date),
    };

    assert_valid_concession_rule(discount_type, discount_value, effective_from, effective_to)?;

    let updated = update_concession(
        &state.pool,
        id,
        &UpdateConcessionRepoInput {
            discount_type,
            discount_value,
            effective_from,
            effective_to,
            reason,
            is_active: req.is_active.unwrap_or(existing.is_active),
            approved_by: actor_id,
        },
    )
    .await?;

    write_concession_audit(
        state,
        actor_id,
        "finance-fee-configs.update-concession",
        &updated,
    )
    .await;

    Ok(StudentFeeConcessionDto::from(updated))
}
