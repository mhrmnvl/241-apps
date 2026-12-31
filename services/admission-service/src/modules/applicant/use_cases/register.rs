use service_kit::error::AppError;
use uuid::Uuid;

use crate::clients::account_provisioning::ProvisionAccountInput;
use crate::modules::applicant::domain::dto::{RegisterApplicantInput, RegisteredApplicantDto};
use crate::modules::applicant::domain::validation::{RegisterContact, validate_register_input};
use crate::modules::applicant::repo::draft::create_draft_application;
use crate::modules::applicant::repo::models::CreateDraftInput;
use crate::modules::waves::{WaveRow, find_active_wave, find_open_wave, is_wave_full_by_id};
use crate::shared::time::admission_today;
use crate::state::AdmissionState;

async fn resolve_target_grade(
    state: &AdmissionState,
    grade_id: Option<Uuid>,
) -> Result<Option<(Uuid, i32)>, AppError> {
    let Some(id) = grade_id else {
        return Ok(None);
    };
    let grades = state.reference_lookup.active_grades().await?;
    let grade = grades
        .into_iter()
        .find(|g| g.id == id)
        .ok_or_else(|| AppError::bad_request("GRADE_NOT_FOUND"))?;
    Ok(Some((grade.id, grade.level)))
}

async fn resolve_wave(state: &AdmissionState, wave_id: Option<Uuid>) -> Result<WaveRow, AppError> {
    let today = admission_today(&state.tz);
    let wave = match wave_id {
        Some(id) => find_open_wave(&state.pool, id, today).await?,
        None => find_active_wave(&state.pool, today).await?,
    }
    .ok_or_else(|| AppError::conflict("NO_OPEN_WAVE"))?;

    if wave_id.is_some() && is_wave_full_by_id(&state.pool, wave.id).await? {
        return Err(AppError::conflict("WAVE_FULL"));
    }
    Ok(wave)
}

fn build_draft_input(
    wave: &WaveRow,
    user_id: Uuid,
    contact: RegisterContact,
    grade: Option<(Uuid, i32)>,
    input: &RegisterApplicantInput,
) -> CreateDraftInput {
    CreateDraftInput {
        wave_id: wave.id,
        wave_code: wave.code.clone(),
        registration_fee: wave.registration_fee,
        user_id,
        full_name: input.full_name.trim().to_owned(),
        username: contact.username,
        phone: contact.phone,
        admission_type: grade.and(input.admission_type),
        target_grade_id: grade.map(|(id, _)| id),
        target_grade_level: grade.map(|(_, lvl)| lvl),
    }
}

async fn compensate_account(state: &AdmissionState, user_id: Uuid) {
    if let Err(err) = state.account_provisioning.take_back(user_id).await {
        tracing::error!(
            user_id = %user_id,
            error = %err,
            "failed to take back account after registration failure"
        );
        if let Err(err) = state.account_provisioning.deprovision(user_id).await {
            tracing::error!(
                user_id = %user_id,
                error = %err,
                "failed to deprovision account after registration failure"
            );
        }
    }
}

async fn insert_draft_or_deprovision(
    state: &AdmissionState,
    wave: &WaveRow,
    user_id: Uuid,
    contact: RegisterContact,
    grade: Option<(Uuid, i32)>,
    input: &RegisterApplicantInput,
) -> Result<RegisteredApplicantDto, AppError> {
    let username = contact.username.clone();
    let draft_input = build_draft_input(wave, user_id, contact, grade, input);
    match create_draft_application(&state.pool, &draft_input).await {
        Ok(created) => Ok(RegisteredApplicantDto {
            id: created.id,
            registration_number: created.registration_number,
            username,
        }),
        Err(err) => {
            compensate_account(state, user_id).await;
            Err(err)
        }
    }
}

pub(crate) async fn register_applicant(
    state: &AdmissionState,
    input: RegisterApplicantInput,
) -> Result<RegisteredApplicantDto, AppError> {
    let contact = validate_register_input(&input)?;
    let grade = resolve_target_grade(state, input.target_grade_id).await?;
    let wave = resolve_wave(state, input.wave_id).await?;

    let lookup = state.account_provisioning.lookup(&contact.username).await?;
    if lookup.username_taken {
        return Err(AppError::conflict("EMAIL_ALREADY_REGISTERED"));
    }

    let password_hash = state.password_hasher.hash(&input.password).await?;
    let provisioned = state
        .account_provisioning
        .provision(&ProvisionAccountInput {
            username: contact.username.clone(),
            password_hash,
            role_code: Some("APPLICANT".to_owned()),
        })
        .await?;

    insert_draft_or_deprovision(state, &wave, provisioned.id, contact, grade, &input).await
}
