use platform_core::error::AppError;
use uuid::Uuid;

use super::detail_enrich::load_admin_detail;
use crate::modules::applications::domain::dto::ApplicationReviewDto;
use crate::modules::applications::repo::queries_detail::{
    count_duplicate_nik, list_document_types_for_application,
};
use crate::modules::waves::is_wave_full_by_id;
use crate::shared::enums::AdmissionPaymentStatus;
use crate::state::AdmissionState;

async fn check_duplicate_nik(
    state: &AdmissionState,
    nik: Option<&str>,
    exclude_id: Uuid,
) -> Result<i64, AppError> {
    let Some(trimmed) = nik.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(0);
    };
    count_duplicate_nik(&state.pool, trimmed, exclude_id).await
}

pub(in crate::modules::applications) async fn execute(
    state: &AdmissionState,
    application_id: Uuid,
) -> Result<ApplicationReviewDto, AppError> {
    let application = load_admin_detail(state, application_id)
        .await?
        .ok_or_else(|| AppError::not_found("Pendaftar tidak ditemukan"))?;

    let payment_verified = application
        .payment
        .as_ref()
        .is_some_and(|p| p.status == AdmissionPaymentStatus::Verified);

    let (duplicate_nik_count, document_types, full) = tokio::try_join!(
        check_duplicate_nik(state, application.nik.as_deref(), application.id),
        list_document_types_for_application(&state.pool, application.id),
        async {
            if payment_verified {
                Ok(false)
            } else {
                is_wave_full_by_id(&state.pool, application.wave_id).await
            }
        }
    )?;

    Ok(ApplicationReviewDto {
        application,
        duplicate_nik_count,
        document_types,
        wave_is_full: full,
    })
}
