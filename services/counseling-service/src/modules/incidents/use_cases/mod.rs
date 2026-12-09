pub(super) mod create;
pub(super) mod delete;
pub(super) mod delete_evidence;
pub(super) mod get;
pub(super) mod list;
pub(super) mod update;
pub(super) mod upload_evidence;

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::audit_log::{AuditLogClient, AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::attachments::AttachmentSummaryDto;
use crate::modules::ethics::EthicsSeverity;
use crate::modules::incidents::domain::{IncidentKind, IncidentStatus};
use crate::modules::incidents::repo::IncidentRecord;
use crate::modules::incidents::repo::evidences::IncidentEvidenceRecord;
use crate::state::CounselingState;

pub(crate) use list::IncidentDto;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IncidentEvidenceDto {
    pub id: Uuid,
    pub incident_id: Uuid,
    pub attachment: AttachmentSummaryDto,
    pub caption: Option<String>,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
}

impl From<IncidentEvidenceRecord> for IncidentEvidenceDto {
    fn from(record: IncidentEvidenceRecord) -> Self {
        Self {
            id: record.id,
            incident_id: record.incident_id,
            attachment: AttachmentSummaryDto::from(record.attachment),
            caption: record.caption,
            sort_order: record.sort_order,
            created_at: record.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IncidentDetailDto {
    pub id: Uuid,
    pub kind: IncidentKind,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<String>,
    pub student_name_snapshot: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<String>,
    pub semester_id: Option<Uuid>,
    pub ethics_rule_id: Option<Uuid>,
    pub ethics_rule_code: Option<String>,
    pub ethics_rule_article: Option<String>,
    pub ethics_rule_title: Option<String>,
    pub occurred_on: NaiveDate,
    pub occurred_time: Option<String>,
    pub severity: EthicsSeverity,
    pub points: i32,
    pub summary: String,
    pub chronology: Option<String>,
    pub location: Option<String>,
    pub action_taken: Option<String>,
    pub status: IncidentStatus,
    pub evidence_count: i64,
    pub reported_by_user_id: Uuid,
    pub reported_by_name: Option<String>,
    pub recorded_by_user_id: Uuid,
    pub recorded_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub evidences: Vec<IncidentEvidenceDto>,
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

pub(super) fn map_incident_detail(
    record: IncidentRecord,
    evidences: Vec<IncidentEvidenceRecord>,
    names: &HashMap<Uuid, String>,
) -> IncidentDetailDto {
    let mapped_evidences = evidences
        .into_iter()
        .map(IncidentEvidenceDto::from)
        .collect();
    IncidentDetailDto {
        id: record.id,
        kind: record.kind,
        student_id: record.student_id,
        student_user_id: record.student_user_id,
        student_nis_snapshot: record.student_nis_snapshot,
        student_name_snapshot: record.student_name_snapshot,
        classroom_id: record.classroom_id,
        classroom_name_snapshot: record.classroom_name_snapshot,
        semester_id: record.semester_id,
        ethics_rule_id: record.ethics_rule_id,
        ethics_rule_code: record.ethics_rule_code,
        ethics_rule_article: record.ethics_rule_article,
        ethics_rule_title: record.ethics_rule_title,
        occurred_on: record.occurred_on,
        occurred_time: record.occurred_time,
        severity: record.severity,
        points: record.points,
        summary: record.summary,
        chronology: record.chronology,
        location: record.location,
        action_taken: record.action_taken,
        status: record.status,
        evidence_count: record.evidence_count,
        reported_by_user_id: record.reported_by_user_id,
        reported_by_name: names.get(&record.reported_by_user_id).cloned(),
        recorded_by_user_id: record.recorded_by_user_id,
        recorded_by_name: names.get(&record.recorded_by_user_id).cloned(),
        created_at: record.created_at,
        updated_at: record.updated_at,
        evidences: mapped_evidences,
    }
}

pub(super) async fn write_incident_audit(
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
