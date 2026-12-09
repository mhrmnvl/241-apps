pub(super) mod create;
pub(super) mod delete;
pub(super) mod dto;
pub(super) mod get;
pub(super) mod list;
pub(super) mod sessions;
pub(super) mod sync_incidents;
pub(super) mod update;

use std::collections::{HashMap, HashSet};

use platform_core::audit_log::{AuditLogClient, AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::modules::cases::repo::{CaseRecord, SessionRecord};
use crate::state::CounselingState;

pub(crate) use dto::{CaseDetailDto, CaseDto, LinkedCaseIncidentDto};
pub(crate) use sessions::CounselingSessionDto;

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

pub(super) fn build_case_audit_meta(record: &CaseRecord) -> Value {
    json!({
        "caseNumber": record.case_number,
        "studentId": record.student_id,
        "category": record.category,
        "source": record.source,
        "status": record.status,
        "assignedCounselorUserId": record.assigned_counselor_user_id,
        "openedOn": record.opened_on,
        "closedOn": record.closed_on,
        "incidentCount": record.incident_count,
    })
}

pub(super) fn build_session_audit_meta(record: &SessionRecord) -> Value {
    json!({
        "caseId": record.case_id,
        "sessionDate": record.session_date,
        "sessionTime": record.session_time,
        "method": record.method,
        "counselorUserId": record.counselor_user_id,
        "nextFollowUpDate": record.next_follow_up_date,
    })
}

pub(super) async fn write_case_audit(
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
