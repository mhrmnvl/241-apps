use platform_core::error::AppError;

use super::verify::verify_with_audit;
use crate::modules::applicant::{UploadPaymentProofInput, upload_payment_proof_for_application};
use crate::modules::payments::domain::dto::{
    PaymentDecisionDto, VerifyPaymentInput, VerifyPaymentStatus,
};
use crate::state::AdmissionState;

pub(in crate::modules::payments) async fn execute(
    state: &AdmissionState,
    input: UploadPaymentProofInput,
) -> Result<PaymentDecisionDto, AppError> {
    if input.file.is_none() {
        return Err(AppError::bad_request_code(
            "EMPTY_FILE",
            "Bukti pembayaran wajib diunggah",
        ));
    }
    let application_id = input.application_id;
    let admin_id = input.uploaded_by;
    let _uploaded = upload_payment_proof_for_application(state, input).await?;
    let verified = verify_with_audit(
        state,
        VerifyPaymentInput {
            application_id,
            status: VerifyPaymentStatus::Verified,
            note: None,
            admin_id,
        },
        "admission.payment.add",
    )
    .await?;
    Ok(PaymentDecisionDto::from(verified))
}
