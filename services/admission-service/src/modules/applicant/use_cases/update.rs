use std::collections::HashMap;

use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use super::update_addresses::resolve_addresses;
use super::update_refs::{
    SettledParent, build_option_checks, collect_attachment_file_ids, fetch_and_verify_options,
};
use crate::modules::applicant::domain::dto_detail::ApplicationDetailDto;
use crate::modules::applicant::domain::dto_request::{
    UpdateApplicationScholarshipRequest, UpdateMyApplicationRequest,
};
use crate::modules::applicant::domain::parents::settle_guardian;
use crate::modules::applicant::domain::validation::settle_kip;
use crate::modules::applicant::domain::validation_update::validate_update_request;
use crate::modules::applicant::repo::models::UpdateApplicationDbInput;
use crate::modules::applicant::repo::reader::find_application_detail_by_id;
use crate::modules::applicant::repo::reader::find_application_detail_by_user;
use crate::modules::applicant::repo::reader_refs::count_owned_files;
use crate::modules::applicant::repo::writer::update_application_tx;
use crate::platform::option_lists::OptionListKey;
use crate::shared::enums::is_editable;
use crate::state::AdmissionState;

async fn verify_options_and_files(
    state: &AdmissionState,
    app: &ApplicationDetailDto,
    req: &mut UpdateMyApplicationRequest,
    settled_parents: Option<&[SettledParent]>,
) -> Result<Option<Vec<UpdateApplicationScholarshipRequest>>, AppError> {
    let checks = build_option_checks(app, req, settled_parents);
    let found_options = fetch_and_verify_options(&checks, &state.reference_lookup).await?;

    let file_ids = collect_attachment_file_ids(req);
    if !file_ids.is_empty() {
        let expected = i64::try_from(file_ids.len()).unwrap_or(i64::MAX);
        if count_owned_files(&state.pool, app.id, &file_ids).await? != expected {
            return Err(AppError::bad_request("Lampiran tidak ditemukan"));
        }
    }

    let Some(sch) = req.scholarships.take() else {
        return Ok(None);
    };
    let cat_names: HashMap<Uuid, String> = found_options
        .iter()
        .filter(|((k, _), _)| *k == OptionListKey::ScholarshipCategories)
        .map(|((_, id), opt)| (*id, opt.name.clone()))
        .collect();
    Ok(Some(settle_kip(sch, &cat_names)?))
}

fn settle_parents_input(
    req: &mut UpdateMyApplicationRequest,
    birth_dates: Vec<Option<NaiveDate>>,
) -> Option<Vec<SettledParent>> {
    req.parents.take().map(|list| {
        let wrapped: Vec<SettledParent> = list
            .into_iter()
            .zip(birth_dates)
            .map(|(p, birth_date)| {
                let is_primary = p.is_primary.unwrap_or(false);
                SettledParent {
                    req: p,
                    birth_date,
                    is_primary,
                }
            })
            .collect();
        settle_guardian(wrapped)
    })
}

async fn apply_update(
    state: &AdmissionState,
    app: ApplicationDetailDto,
    mut req: UpdateMyApplicationRequest,
) -> Result<ApplicationDetailDto, AppError> {
    if !is_editable(app.status) {
        return Err(AppError::conflict(
            "APPLICATION_NOT_EDITABLE",
            "Formulir hanya bisa diubah saat masih draf atau diminta revisi",
        ));
    }
    let validated = validate_update_request(&req)?;
    let settled_parents = settle_parents_input(&mut req, validated.parent_birth_dates);
    let scholarships =
        verify_options_and_files(state, &app, &mut req, settled_parents.as_deref()).await?;
    let (student_region, parents, sync_shared_address) = resolve_addresses(
        &app,
        &req,
        settled_parents.as_deref(),
        state.region_lookup.as_ref(),
    )
    .await?;

    let achievements = req.achievements.take();
    let app_id = app.id;
    update_application_tx(
        &state.pool,
        &UpdateApplicationDbInput {
            application_id: app_id,
            scalar: req,
            birth_date: validated.birth_date,
            student_region,
            parents,
            sync_shared_address,
            achievements,
            scholarships,
        },
    )
    .await?;

    find_application_detail_by_id(&state.pool, state.reference_lookup.as_ref(), app_id)
        .await?
        .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))
}

pub async fn update_my_application(
    state: &AdmissionState,
    user_id: Uuid,
    req: UpdateMyApplicationRequest,
) -> Result<ApplicationDetailDto, AppError> {
    let app =
        find_application_detail_by_user(&state.pool, state.reference_lookup.as_ref(), user_id)
            .await?
            .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    apply_update(state, app, req).await
}

pub async fn update_application_by_id(
    state: &AdmissionState,
    application_id: Uuid,
    req: UpdateMyApplicationRequest,
) -> Result<ApplicationDetailDto, AppError> {
    let app =
        find_application_detail_by_id(&state.pool, state.reference_lookup.as_ref(), application_id)
            .await?
            .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    apply_update(state, app, req).await
}
