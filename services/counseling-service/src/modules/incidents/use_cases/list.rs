use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, SortOrder};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::ethics::EthicsSeverity;
use crate::modules::incidents::domain::{IncidentKind, IncidentSortBy, IncidentStatus};
use crate::modules::incidents::repo::{self, IncidentRecord};
use crate::modules::incidents::use_cases::resolve_user_names;
use crate::state::CounselingState;

#[derive(Debug, Clone, Default)]
pub(crate) struct ListIncidentsFilter {
    pub kind: Option<IncidentKind>,
    pub student_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub severity: Option<EthicsSeverity>,
    pub status: Option<IncidentStatus>,
    pub date_from: Option<NaiveDate>,
    pub date_to: Option<NaiveDate>,
    pub search: Option<String>,
    pub sort_by: IncidentSortBy,
    pub sort_order: SortOrder,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IncidentDto {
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
}

pub(crate) struct PagedIncidents {
    pub items: Vec<IncidentDto>,
    pub total: i64,
}

fn map_incident_dto(record: IncidentRecord, names: &HashMap<Uuid, String>) -> IncidentDto {
    IncidentDto {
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
    }
}

pub(crate) async fn execute(
    state: &CounselingState,
    filter: &ListIncidentsFilter,
    page: NormalizedPagination,
) -> Result<PagedIncidents, AppError> {
    let (records, total) = repo::queries::list_paged(&state.pool, filter, page).await?;
    let user_ids: Vec<Uuid> = records
        .iter()
        .flat_map(|r| [r.reported_by_user_id, r.recorded_by_user_id])
        .collect();
    let names = resolve_user_names(state, &user_ids).await?;
    let items = records
        .into_iter()
        .map(|record| map_incident_dto(record, &names))
        .collect();
    Ok(PagedIncidents { items, total })
}
