use platform_core::error::AppError;
use uuid::Uuid;

use super::write_concession_audit;
use crate::modules::fee_configs::domain::{
    MAX_REASON_LEN, assert_valid_concession_rule, validate_required_text,
};
use crate::modules::fee_configs::dto::{
    CreateStudentFeeConcessionRequest, StudentFeeConcessionDto,
};
use crate::modules::fee_configs::repo::concession_repo::{
    CreateConcessionRepoInput, insert_concession,
};
use crate::modules::fee_configs::repo::fee_type_repo::find_fee_type_by_id;
use crate::state::FinanceState;

pub(in crate::modules::fee_configs) async fn execute(
    state: &FinanceState,
    req: CreateStudentFeeConcessionRequest,
    actor_id: Uuid,
) -> Result<StudentFeeConcessionDto, AppError> {
    let reason = validate_required_text(&req.reason, "Alasan potongan", MAX_REASON_LEN)?;
    assert_valid_concession_rule(
        req.discount_type,
        req.discount_value,
        req.effective_from,
        req.effective_to,
    )?;
    validate_target_fee_and_user(state, req.fee_type_id, req.user_id).await?;

    let created = insert_concession(
        &state.pool,
        &CreateConcessionRepoInput {
            user_id: req.user_id,
            fee_type_id: req.fee_type_id,
            discount_type: req.discount_type,
            discount_value: req.discount_value,
            effective_from: req.effective_from,
            effective_to: req.effective_to,
            reason,
            is_active: req.is_active.unwrap_or(true),
            approved_by: actor_id,
        },
    )
    .await?;

    write_concession_audit(
        state,
        actor_id,
        "finance-fee-configs.create-concession",
        &created,
    )
    .await;
    Ok(StudentFeeConcessionDto::from(created))
}

async fn validate_target_fee_and_user(
    state: &FinanceState,
    fee_type_id: Uuid,
    user_id: Uuid,
) -> Result<(), AppError> {
    let (fee_type, student_id) = tokio::try_join!(
        find_fee_type_by_id(&state.pool, fee_type_id),
        state.student_lookup.find_student_id_by_user_id(user_id),
    )?;
    let fee_type = fee_type.ok_or_else(|| AppError::not_found("Jenis biaya tidak ditemukan"))?;
    if !fee_type.is_active {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            format!("Jenis biaya {} sedang tidak aktif", fee_type.code),
        ));
    }
    if student_id.is_none() {
        let applications = state.admission_lookup.find_by_user_ids(&[user_id]).await?;
        if applications.is_empty() {
            return Err(AppError::not_found(
                "Santri atau pendaftar PPDB tidak ditemukan",
            ));
        }
    }
    Ok(())
}
