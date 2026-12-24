pub(super) mod attachments;
pub(super) mod create;
pub(super) mod delete;
pub(super) mod detail_mapper;
pub(super) mod dto;
pub(super) mod get;
pub(super) mod issue;
pub(super) mod list;
pub(super) mod mappers;
pub(super) mod resolve_inputs;
pub(super) mod resolve_subjects;
pub(super) mod settings;
pub(super) mod settings_dto;
pub(super) mod signed_archive;
pub(super) mod signer_people;
pub(super) mod signers;
pub(super) mod snapshot_loader;
pub(super) mod update;
pub(super) mod update_subjects;
pub(super) mod void_letter;

use std::collections::{HashMap, HashSet};

use platform_core::audit_log::{AuditLogClient, AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::Value;
use uuid::Uuid;

use crate::state::CounselingState;

pub(crate) use dto::{
    LetterAttachmentDto, LetterDetailDto, LetterSubjectDto, LetterSummaryDto,
    LinkedLetterActivityDto, LinkedLetterCaseDto, LinkedLetterIncidentDto,
};
pub(crate) use settings_dto::{LetterCounterDto, LetterSettingsDto, LetterSignerDto};

pub(super) async fn resolve_user_names(
    state: &CounselingState,
    user_ids: &[Uuid],
) -> Result<HashMap<Uuid, String>, AppError> {
    let unique: Vec<Uuid> = user_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if unique.is_empty() {
        return Ok(HashMap::new());
    }
    state.profile_lookup.resolve_names(&unique).await
}

pub(super) async fn resolve_user_names_best_effort(
    state: &CounselingState,
    user_ids: &[Uuid],
) -> HashMap<Uuid, String> {
    match resolve_user_names(state, user_ids).await {
        Ok(names) => names,
        Err(err) => {
            tracing::warn!(error = %err, "post-commit profile name lookup failed");
            HashMap::new()
        }
    }
}

pub(super) async fn write_letter_audit(
    audit_log: &dyn AuditLogClient,
    actor_user_id: &str,
    action: &str,
    resource: &str,
    resource_id: Uuid,
    metadata: Option<Value>,
) {
    safe_write_audit(
        audit_log,
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: action.to_owned(),
            resource: resource.to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata,
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
