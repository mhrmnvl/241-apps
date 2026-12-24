use platform_core::error::AppError;
use uuid::Uuid;

use super::late_due_dates::with_late_due_dates;
use crate::modules::applicant::domain::dto_detail::MyApplicationDto;
use crate::modules::applicant::repo::reader::find_application_detail_by_user;
use crate::modules::document_types::list_active_document_types;
use crate::modules::waves::is_wave_full_by_id;
use crate::shared::enums::AdmissionPaymentStatus;
use crate::state::AdmissionState;

pub(crate) async fn execute(
    state: &AdmissionState,
    user_id: Uuid,
) -> Result<MyApplicationDto, AppError> {
    let application =
        find_application_detail_by_user(&state.pool, state.reference_lookup.as_ref(), user_id)
            .await?
            .ok_or_else(|| AppError::not_found("APPLICATION_NOT_FOUND"))?;

    let active_types = list_active_document_types(&state.pool).await?;
    let academic_year_id = application.wave.as_ref().map(|w| w.academic_year_id);
    let document_types = with_late_due_dates(
        &active_types,
        academic_year_id,
        state.reference_lookup.as_ref(),
    )
    .await;

    let payment_verified = application
        .payment
        .as_ref()
        .is_some_and(|p| p.status == AdmissionPaymentStatus::Verified);
    let wave_is_full =
        !payment_verified && is_wave_full_by_id(&state.pool, application.wave_id).await?;

    Ok(MyApplicationDto {
        application,
        document_types,
        wave_is_full,
    })
}
