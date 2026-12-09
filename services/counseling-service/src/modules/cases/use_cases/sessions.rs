use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use serde::Serialize;
use serde_json::json;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::cases::domain::{CreateSessionInput, SessionMethod, UpdateSessionInput};
use crate::modules::cases::repo;
use crate::modules::cases::repo::{NewSession, SessionRecord};
use crate::modules::cases::use_cases::{
    build_session_audit_meta, resolve_user_names, resolve_user_names_best_effort, write_case_audit,
};
use crate::state::CounselingState;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CounselingSessionDto {
    pub id: Uuid,
    pub case_id: Uuid,
    pub session_date: NaiveDate,
    pub session_time: Option<String>,
    pub method: SessionMethod,
    pub location: Option<String>,
    pub attendees_summary: Option<String>,
    pub confidential_notes: String,
    pub assessment: Option<String>,
    pub action_plan: Option<String>,
    pub next_follow_up_date: Option<NaiveDate>,
    pub counselor_user_id: Uuid,
    pub counselor_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

fn map_session_dto(record: SessionRecord, names: &HashMap<Uuid, String>) -> CounselingSessionDto {
    CounselingSessionDto {
        id: record.id,
        case_id: record.case_id,
        session_date: record.session_date,
        session_time: record.session_time,
        method: record.method,
        location: record.location,
        attendees_summary: record.attendees_summary,
        confidential_notes: record.confidential_notes,
        assessment: record.assessment,
        action_plan: record.action_plan,
        next_follow_up_date: record.next_follow_up_date,
        counselor_user_id: record.counselor_user_id,
        counselor_name: names.get(&record.counselor_user_id).cloned(),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

pub(crate) async fn list(
    state: &CounselingState,
    case_id: Uuid,
) -> Result<Vec<CounselingSessionDto>, AppError> {
    let records = repo::sessions::list_for_case(&state.pool, case_id).await?;
    let user_ids: Vec<Uuid> = records.iter().map(|r| r.counselor_user_id).collect();
    let names = resolve_user_names(state, &user_ids).await?;
    Ok(records
        .into_iter()
        .map(|record| map_session_dto(record, &names))
        .collect())
}

pub(crate) async fn create(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    case_id: Uuid,
    input: CreateSessionInput,
) -> Result<CounselingSessionDto, AppError> {
    let validated = input.validate()?;
    let counselor_id = validated.counselor_user_id.unwrap_or(actor_uuid);
    let names = resolve_user_names(state, &[counselor_id]).await?;
    let row = NewSession::from_input(&validated, counselor_id);
    let created = repo::sessions::insert_session(&state.pool, case_id, &row).await?;
    let audit_meta = build_session_audit_meta(&created);
    let dto = map_session_dto(created, &names);
    write_case_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.session.created",
        "counseling_session",
        dto.id,
        Some(audit_meta),
    )
    .await;
    Ok(dto)
}

pub(crate) async fn update(
    state: &CounselingState,
    actor_user_id: &str,
    case_id: Uuid,
    session_id: Uuid,
    input: UpdateSessionInput,
) -> Result<CounselingSessionDto, AppError> {
    let validated = input.validate()?;
    let updated =
        repo::sessions::update_session(&state.pool, case_id, session_id, &validated).await?;
    let audit_meta = build_session_audit_meta(&updated);
    write_case_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.session.updated",
        "counseling_session",
        updated.id,
        Some(audit_meta),
    )
    .await;
    let names = resolve_user_names_best_effort(state, &[updated.counselor_user_id]).await;
    Ok(map_session_dto(updated, &names))
}

pub(crate) async fn delete(
    state: &CounselingState,
    actor_user_id: &str,
    case_id: Uuid,
    session_id: Uuid,
) -> Result<(), AppError> {
    repo::sessions::soft_delete_session(&state.pool, case_id, session_id).await?;
    write_case_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.session.deleted",
        "counseling_session",
        session_id,
        Some(json!({ "caseId": case_id })),
    )
    .await;
    Ok(())
}
