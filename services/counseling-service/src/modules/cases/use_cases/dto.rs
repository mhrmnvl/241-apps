use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::cases::domain::{CaseCategory, CaseSource, CaseStatus};
use crate::modules::cases::repo::{CaseRecord, LinkedCaseIncidentRecord};
use crate::modules::ethics::EthicsSeverity;
use crate::modules::incidents::{IncidentKind, IncidentStatus};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CaseDto {
    pub id: Uuid,
    pub case_number: String,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis: Option<String>,
    pub student_name: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name: Option<String>,
    pub semester_id: Option<Uuid>,
    pub category: CaseCategory,
    pub source: CaseSource,
    pub title: String,
    pub summary: Option<String>,
    pub status: CaseStatus,
    pub assigned_counselor_user_id: Option<Uuid>,
    pub assigned_counselor_name: Option<String>,
    pub opened_on: NaiveDate,
    pub closed_on: Option<NaiveDate>,
    pub session_count: i64,
    pub incident_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LinkedCaseIncidentDto {
    pub id: Uuid,
    pub kind: IncidentKind,
    pub ethics_rule_id: Option<Uuid>,
    pub ethics_rule_code: Option<String>,
    pub ethics_rule_title: Option<String>,
    pub occurred_on: NaiveDate,
    pub occurred_time: Option<String>,
    pub severity: EthicsSeverity,
    pub points: i32,
    pub summary: String,
    pub status: IncidentStatus,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CaseDetailDto {
    pub id: Uuid,
    pub case_number: String,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis: Option<String>,
    pub student_name: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name: Option<String>,
    pub semester_id: Option<Uuid>,
    pub category: CaseCategory,
    pub source: CaseSource,
    pub title: String,
    pub summary: Option<String>,
    pub status: CaseStatus,
    pub assigned_counselor_user_id: Option<Uuid>,
    pub assigned_counselor_name: Option<String>,
    pub opened_on: NaiveDate,
    pub closed_on: Option<NaiveDate>,
    pub session_count: i64,
    pub incident_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub linked_incidents: Vec<LinkedCaseIncidentDto>,
}

pub(super) fn map_case_dto(record: CaseRecord, names: &HashMap<Uuid, String>) -> CaseDto {
    let assigned_counselor_name = record
        .assigned_counselor_user_id
        .and_then(|id| names.get(&id).cloned());
    CaseDto {
        id: record.id,
        case_number: record.case_number,
        student_id: record.student_id,
        student_user_id: record.student_user_id,
        student_nis: record.student_nis_snapshot,
        student_name: record.student_name_snapshot,
        classroom_id: record.classroom_id,
        classroom_name: record.classroom_name_snapshot,
        semester_id: record.semester_id,
        category: record.category,
        source: record.source,
        title: record.title,
        summary: record.summary,
        status: record.status,
        assigned_counselor_user_id: record.assigned_counselor_user_id,
        assigned_counselor_name,
        opened_on: record.opened_on,
        closed_on: record.closed_on,
        session_count: record.session_count,
        incident_count: record.incident_count,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

impl From<LinkedCaseIncidentRecord> for LinkedCaseIncidentDto {
    fn from(record: LinkedCaseIncidentRecord) -> Self {
        Self {
            id: record.id,
            kind: record.kind,
            ethics_rule_id: record.ethics_rule_id,
            ethics_rule_code: record.ethics_rule_code,
            ethics_rule_title: record.ethics_rule_title,
            occurred_on: record.occurred_on,
            occurred_time: record.occurred_time,
            severity: record.severity,
            points: record.points,
            summary: record.summary,
            status: record.status,
        }
    }
}

pub(super) fn map_case_detail(
    record: CaseRecord,
    linked_incidents: Vec<LinkedCaseIncidentRecord>,
    names: &HashMap<Uuid, String>,
) -> CaseDetailDto {
    let summary = map_case_dto(record, names);
    let mapped_incidents = linked_incidents
        .into_iter()
        .map(LinkedCaseIncidentDto::from)
        .collect();
    CaseDetailDto {
        id: summary.id,
        case_number: summary.case_number,
        student_id: summary.student_id,
        student_user_id: summary.student_user_id,
        student_nis: summary.student_nis,
        student_name: summary.student_name,
        classroom_id: summary.classroom_id,
        classroom_name: summary.classroom_name,
        semester_id: summary.semester_id,
        category: summary.category,
        source: summary.source,
        title: summary.title,
        summary: summary.summary,
        status: summary.status,
        assigned_counselor_user_id: summary.assigned_counselor_user_id,
        assigned_counselor_name: summary.assigned_counselor_name,
        opened_on: summary.opened_on,
        closed_on: summary.closed_on,
        session_count: summary.session_count,
        incident_count: summary.incident_count,
        created_at: summary.created_at,
        updated_at: summary.updated_at,
        linked_incidents: mapped_incidents,
    }
}
