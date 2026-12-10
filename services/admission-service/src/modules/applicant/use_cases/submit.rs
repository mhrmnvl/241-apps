use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::applicant::domain::dto_detail::ApplicationDetailDto;
use crate::modules::applicant::domain::submit_rules::missing_submission_fields;
use crate::modules::applicant::repo::reader::{
    find_application_detail_by_id, find_application_detail_by_user,
};
use crate::modules::applicant::repo::writer::submit_application_tx;
use crate::modules::document_types::{DocumentTypeRow, list_active_document_types};
use crate::modules::verification::verify_when_ready;
use crate::modules::waves::find_open_wave;
use crate::platform::option_lists::OptionListKey;
use crate::shared::enums::{AdmissionDocumentRequirement, AdmissionStatus, assert_transition};
use crate::shared::time::admission_today;
use crate::state::AdmissionState;

async fn submit_detail(
    state: &AdmissionState,
    app: ApplicationDetailDto,
) -> Result<ApplicationDetailDto, AppError> {
    if app.status == AdmissionStatus::Rejected {
        return Err(AppError::conflict(
            "REJECTED_CANNOT_RESUBMIT",
            "Pendaftaran yang ditolak tidak bisa dikirim ulang",
        ));
    }
    assert_transition(app.status, AdmissionStatus::Submitted)?;

    let today = admission_today(state.tz);
    if find_open_wave(&state.pool, app.wave_id, today)
        .await?
        .is_none()
    {
        return Err(AppError::conflict(
            "WAVE_CLOSED",
            "Gelombang pendaftaran sudah ditutup",
        ));
    }

    let status_ids: Vec<Uuid> = app
        .parents
        .iter()
        .filter_map(|p| p.life_status_id)
        .collect();
    let life_statuses = state
        .reference_lookup
        .options_by_ids(OptionListKey::ParentLifeStatuses, &status_ids)
        .await?;
    let life_map: HashMap<Uuid, String> =
        life_statuses.into_iter().map(|s| (s.id, s.name)).collect();

    let required_docs: Vec<DocumentTypeRow> = list_active_document_types(&state.pool)
        .await?
        .into_iter()
        .filter(|dt| dt.requirement == AdmissionDocumentRequirement::Required)
        .collect();

    let missing = missing_submission_fields(&app, &life_map, &required_docs);
    if !missing.is_empty() {
        return Err(AppError::bad_request(format!(
            "Data belum lengkap: {}",
            missing.join(", ")
        )));
    }

    submit_application_tx(&state.pool, app.id).await?;
    let _ = verify_when_ready(state, app.id, None).await;

    find_application_detail_by_id(&state.pool, state.reference_lookup.as_ref(), app.id)
        .await?
        .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))
}

pub async fn submit_my_application(
    state: &AdmissionState,
    user_id: Uuid,
) -> Result<ApplicationDetailDto, AppError> {
    let app =
        find_application_detail_by_user(&state.pool, state.reference_lookup.as_ref(), user_id)
            .await?
            .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    submit_detail(state, app).await
}

pub async fn submit_application_by_id(
    state: &AdmissionState,
    application_id: Uuid,
) -> Result<ApplicationDetailDto, AppError> {
    let app =
        find_application_detail_by_id(&state.pool, state.reference_lookup.as_ref(), application_id)
            .await?
            .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    submit_detail(state, app).await
}
