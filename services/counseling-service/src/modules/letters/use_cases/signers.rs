use platform_core::error::AppError;
use platform_core::storage::UploadPolicy;
use serde_json::json;
use uuid::Uuid;

use crate::modules::attachments::{OwnerModule, delete_if_unreferenced, store_attachment};
use crate::modules::letters::domain::{CreateSignerInput, UpdateSignerInput};
use crate::modules::letters::repo::{self, LetterSignerRecord};
use crate::modules::letters::use_cases::mappers::map_signer_dto;
use crate::modules::letters::use_cases::settings_dto::LetterSignerDto;
use crate::modules::letters::use_cases::signer_people::SignerPeople;
use crate::modules::letters::use_cases::write_letter_audit;
use crate::state::CounselingState;

async fn hydrate_signer(
    state: &CounselingState,
    record: LetterSignerRecord,
) -> Result<LetterSignerDto, AppError> {
    let ids: Vec<Uuid> = record.signature_attachment_id.into_iter().collect();
    let att_map = repo::relations::find_attachments_map_by_ids(&state.pool, &ids).await?;
    Ok(map_signer_dto(record, &att_map))
}

pub(crate) async fn list_signers(
    state: &CounselingState,
    is_active: Option<bool>,
) -> Result<Vec<LetterSignerDto>, AppError> {
    let rows = repo::signers::list_signers(&state.pool, is_active).await?;
    let ids: Vec<Uuid> = rows
        .iter()
        .filter_map(|r| r.signature_attachment_id)
        .collect();
    let att_map = repo::relations::find_attachments_map_by_ids(&state.pool, &ids).await?;
    let people = SignerPeople::load(state).await?;
    Ok(rows
        .into_iter()
        .map(|row| map_signer_dto(people.apply(row), &att_map))
        .collect())
}

pub(crate) async fn create_signer(
    state: &CounselingState,
    actor_user_id: &str,
    input: CreateSignerInput,
) -> Result<LetterSignerDto, AppError> {
    let validated = input.validate()?;
    let created = repo::signers::create_signer(&state.pool, &validated).await?;
    let dto = hydrate_signer(state, created).await?;
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.signer.created",
        "counseling_signer",
        dto.id,
        Some(json!({
            "name": dto.name,
            "roleSlot": dto.role_slot,
            "isDefault": dto.is_default,
        })),
    )
    .await;
    Ok(dto)
}

pub(crate) async fn update_signer(
    state: &CounselingState,
    actor_user_id: &str,
    id: Uuid,
    input: UpdateSignerInput,
) -> Result<LetterSignerDto, AppError> {
    let validated = input.validate()?;
    let updated = repo::signer_cmds::update_signer(&state.pool, id, &validated).await?;
    let dto = hydrate_signer(state, updated).await?;
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.signer.updated",
        "counseling_signer",
        dto.id,
        Some(json!({
            "name": dto.name,
            "roleSlot": dto.role_slot,
            "isDefault": dto.is_default,
            "isActive": dto.is_active,
        })),
    )
    .await;
    Ok(dto)
}

pub(crate) async fn delete_signer(
    state: &CounselingState,
    actor_user_id: &str,
    id: Uuid,
) -> Result<(), AppError> {
    let old_sig = repo::signer_cmds::soft_delete_signer(&state.pool, id).await?;
    if let Some(att_id) = old_sig {
        let _ = delete_if_unreferenced(state, att_id).await;
    }
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.signer.deleted",
        "counseling_signer",
        id,
        None,
    )
    .await;
    Ok(())
}

pub(crate) async fn upload_signature(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    id: Uuid,
    file_name: &str,
    bytes: Vec<u8>,
) -> Result<LetterSignerDto, AppError> {
    repo::signers::find_active_signer_by_id(&state.pool, id).await?;
    let attachment = store_attachment(
        state,
        OwnerModule::Letterhead,
        "signers",
        actor_uuid,
        file_name,
        bytes,
        UploadPolicy::image_asset(),
    )
    .await?;
    let new_id = attachment.id;
    let (updated, old_sig) =
        match repo::signer_cmds::update_signer_signature(&state.pool, id, new_id).await {
            Ok(res) => res,
            Err(err) => {
                let _ = delete_if_unreferenced(state, new_id).await;
                return Err(err);
            }
        };
    if let Some(prev_id) = old_sig
        && prev_id != new_id
    {
        let _ = delete_if_unreferenced(state, prev_id).await;
    }
    let dto = hydrate_signer(state, updated).await?;
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.signer.signature_updated",
        "counseling_signer",
        dto.id,
        Some(json!({ "attachmentId": new_id })),
    )
    .await;
    Ok(dto)
}
