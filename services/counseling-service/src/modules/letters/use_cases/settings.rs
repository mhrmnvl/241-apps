use platform_core::error::AppError;
use platform_core::storage::UploadPolicy;
use platform_core::time::today_jakarta;
use serde_json::json;
use uuid::Uuid;

use crate::modules::attachments::{OwnerModule, delete_if_unreferenced, store_attachment};
use crate::modules::letters::domain::{
    LetterAssetKind, UpdateLetterCounterInput, UpdateLetterSettingsInput,
};
use crate::modules::letters::repo::{self, LetterSettingsRecord};
use crate::modules::letters::use_cases::mappers::map_settings_dto;
use crate::modules::letters::use_cases::settings_dto::{LetterCounterDto, LetterSettingsDto};
use crate::modules::letters::use_cases::write_letter_audit;
use crate::state::CounselingState;

async fn hydrate_settings(
    state: &CounselingState,
    record: LetterSettingsRecord,
) -> Result<LetterSettingsDto, AppError> {
    let mut ids = Vec::new();
    ids.extend(record.logo_attachment_id);
    ids.extend(record.stamp_attachment_id);
    let (att_map, school) = tokio::try_join!(
        repo::relations::find_attachments_map_by_ids(&state.pool, &ids),
        state.profile_lookup.get_school_profile(),
    )?;
    Ok(map_settings_dto(record, school, &att_map))
}

pub(crate) async fn get_settings(state: &CounselingState) -> Result<LetterSettingsDto, AppError> {
    let record = repo::settings::get_settings(&state.pool).await?;
    hydrate_settings(state, record).await
}

pub(crate) async fn update_settings(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    input: UpdateLetterSettingsInput,
) -> Result<LetterSettingsDto, AppError> {
    let validated = input.validate()?;
    let updated = repo::settings::update_settings(&state.pool, actor_uuid, &validated).await?;
    let dto = hydrate_settings(state, updated).await?;
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter_settings.updated",
        "counseling_letter_settings",
        dto.id,
        Some(json!({
            "institutionCode": dto.institution_code,
            "numberPattern": dto.number_pattern,
            "defaultCity": dto.default_city,
        })),
    )
    .await;
    Ok(dto)
}

pub(crate) async fn upload_asset(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    kind: LetterAssetKind,
    file_name: &str,
    bytes: Vec<u8>,
) -> Result<LetterSettingsDto, AppError> {
    let attachment = store_attachment(
        state,
        OwnerModule::Letterhead,
        "letterhead",
        actor_uuid,
        file_name,
        bytes,
        UploadPolicy::image_asset(),
    )
    .await?;
    let new_id = attachment.id;
    let (updated, old_id) =
        match repo::settings::update_asset(&state.pool, kind, new_id, actor_uuid).await {
            Ok(res) => res,
            Err(err) => {
                let _ = delete_if_unreferenced(state, new_id).await;
                return Err(err);
            }
        };
    if let Some(prev_id) = old_id
        && prev_id != new_id
    {
        let _ = delete_if_unreferenced(state, prev_id).await;
    }
    let dto = hydrate_settings(state, updated).await?;
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter_settings.asset_updated",
        "counseling_letter_settings",
        dto.id,
        Some(json!({ "kind": kind, "attachmentId": new_id })),
    )
    .await;
    Ok(dto)
}

pub(crate) async fn get_counters(
    state: &CounselingState,
    year: Option<i32>,
) -> Result<Vec<LetterCounterDto>, AppError> {
    let target_year = year.unwrap_or_else(|| i32::from(today_jakarta(&state.tz).year()));
    if !(2000..=2100).contains(&target_year) {
        return Err(AppError::bad_request("INVALID_YEAR"));
    }
    let rows = repo::counters::list_counters_for_year(&state.pool, target_year).await?;
    Ok(rows.into_iter().map(LetterCounterDto::from).collect())
}

pub(crate) async fn update_counter(
    state: &CounselingState,
    actor_user_id: &str,
    input: UpdateLetterCounterInput,
) -> Result<LetterCounterDto, AppError> {
    let validated = input.validate()?;
    let updated = repo::counters::set_counter_floor(&state.pool, &validated).await?;
    let dto = LetterCounterDto::from(updated);
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter_counter.updated",
        "counseling_sequence_counter",
        Uuid::nil(),
        Some(json!({
            "letterType": dto.letter_type,
            "scope": dto.scope,
            "year": dto.year,
            "lastNumber": dto.last_number,
            "maxIssuedSequence": dto.max_issued_sequence,
        })),
    )
    .await;
    Ok(dto)
}
