pub(super) mod create;
pub(super) mod delete;
pub(super) mod get;
pub(super) mod list;
pub(super) mod update;

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::audit_log::{AuditLogClient, AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::gate_passes::domain::{
    GatePassDirection, GatePassReasonCategory, GatePassStatus,
};
use crate::modules::gate_passes::repo::GatePassRecord;
use crate::state::CounselingState;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GatePassDto {
    pub id: Uuid,
    pub pass_number: String,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<String>,
    pub student_name_snapshot: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<String>,
    pub semester_id: Option<Uuid>,
    pub pass_date: NaiveDate,
    pub direction: GatePassDirection,
    pub reason_category: GatePassReasonCategory,
    pub reason: String,
    pub departure_time: String,
    pub expected_return_time: Option<String>,
    pub actual_return_time: Option<String>,
    pub pickup_person_name: Option<String>,
    pub pickup_person_relation: Option<String>,
    pub status: GatePassStatus,
    pub approved_by_user_id: Uuid,
    pub approved_by_name: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub(super) fn map_gate_pass_dto(r: GatePassRecord, names: &HashMap<Uuid, String>) -> GatePassDto {
    let approved_by_name = names.get(&r.approved_by_user_id).cloned();
    GatePassDto {
        id: r.id,
        pass_number: r.pass_number,
        student_id: r.student_id,
        student_user_id: r.student_user_id,
        student_nis_snapshot: r.student_nis_snapshot,
        student_name_snapshot: r.student_name_snapshot,
        classroom_id: r.classroom_id,
        classroom_name_snapshot: r.classroom_name_snapshot,
        semester_id: r.semester_id,
        pass_date: r.pass_date,
        direction: r.direction,
        reason_category: r.reason_category,
        reason: r.reason,
        departure_time: r.departure_time,
        expected_return_time: r.expected_return_time,
        actual_return_time: r.actual_return_time,
        pickup_person_name: r.pickup_person_name,
        pickup_person_relation: r.pickup_person_relation,
        status: r.status,
        approved_by_user_id: r.approved_by_user_id,
        approved_by_name,
        notes: r.notes,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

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

pub(super) async fn write_gate_pass_audit(
    audit_log: &dyn AuditLogClient,
    actor_user_id: &str,
    action: &str,
    resource_id: Uuid,
    metadata: Option<Value>,
) {
    safe_write_audit(
        audit_log,
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: action.to_owned(),
            resource: "student_gate_pass".to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata,
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
