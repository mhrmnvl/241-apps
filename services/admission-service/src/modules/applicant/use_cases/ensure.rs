use platform_core::error::AppError;
use uuid::Uuid;

use super::late_due_dates::with_late_due_dates;
use crate::modules::applicant::domain::dto_detail::{ApplicationDetailDto, MyApplicationDto};
use crate::modules::applicant::repo::draft::ensure_draft_application;
use crate::modules::applicant::repo::reader::{
    find_application_detail_by_id, find_application_detail_by_user,
};
use crate::modules::document_types::list_active_document_types;
use crate::modules::waves::{find_active_wave, is_wave_full_by_id};
use crate::shared::enums::AdmissionPaymentStatus;
use crate::shared::time::admission_today;
use crate::state::AdmissionState;

async fn wrap_my_application(
    state: &AdmissionState,
    application: ApplicationDetailDto,
    just_created: bool,
) -> Result<MyApplicationDto, AppError> {
    let active_types = list_active_document_types(&state.pool).await?;
    let academic_year_id = application.wave.as_ref().map(|w| w.academic_year_id);
    let document_types = with_late_due_dates(
        &active_types,
        academic_year_id,
        state.reference_lookup.as_ref(),
    )
    .await;
    let wave_is_full = if just_created {
        false
    } else {
        let verified = application
            .payment
            .as_ref()
            .is_some_and(|p| p.status == AdmissionPaymentStatus::Verified);
        !verified && is_wave_full_by_id(&state.pool, application.wave_id).await?
    };
    Ok(MyApplicationDto {
        application,
        document_types,
        wave_is_full,
    })
}

pub async fn execute(
    state: &AdmissionState,
    user_id: Uuid,
) -> Result<(bool, MyApplicationDto), AppError> {
    let lookup = state.reference_lookup.as_ref();
    if let Some(existing) = find_application_detail_by_user(&state.pool, lookup, user_id).await? {
        return Ok((false, wrap_my_application(state, existing, false).await?));
    }

    let wave = find_active_wave(&state.pool, admission_today(&state.tz))
        .await?
        .ok_or_else(|| AppError::conflict("NO_OPEN_WAVE", "Pendaftaran sedang tidak dibuka"))?;

    let (created, app_id) = ensure_draft_application(
        &state.pool,
        user_id,
        wave.id,
        &wave.code,
        wave.registration_fee,
    )
    .await?;

    let detail = find_application_detail_by_id(&state.pool, lookup, app_id)
        .await?
        .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    Ok((created, wrap_my_application(state, detail, created).await?))
}
