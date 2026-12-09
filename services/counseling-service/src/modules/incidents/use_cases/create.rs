use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::ethics::EthicsSeverity;
use crate::modules::incidents::domain::CreateIncidentInput;
use crate::modules::incidents::repo;
use crate::modules::incidents::repo::commands::NewIncident;
use crate::modules::incidents::repo::queries::EthicsRuleDefaults;
use crate::modules::incidents::use_cases::{
    IncidentDetailDto, map_incident_detail, resolve_user_names, write_incident_audit,
};
use crate::state::CounselingState;

struct ResolvedStudentSnapshot {
    user_id: Uuid,
    nis: String,
    classroom_id: Option<Uuid>,
    classroom_name: Option<String>,
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

async fn resolve_rule_defaults(
    state: &CounselingState,
    rule_id: Option<Uuid>,
) -> Result<Option<EthicsRuleDefaults>, AppError> {
    match rule_id {
        Some(id) => Ok(Some(
            repo::queries::find_active_ethics_rule(&state.pool, id).await?,
        )),
        None => Ok(None),
    }
}

async fn resolve_classroom_name(
    state: &CounselingState,
    classroom_id: Option<Uuid>,
) -> Result<Option<String>, AppError> {
    let Some(cid) = classroom_id else {
        return Ok(None);
    };
    let classrooms = state.academic_lookup.list_classrooms().await?;
    Ok(classrooms
        .into_iter()
        .find(|c| c.id == cid)
        .map(|c| truncate_chars(c.name.trim(), 80))
        .filter(|name| !name.is_empty()))
}

async fn resolve_student_snapshot(
    state: &CounselingState,
    student_id: Uuid,
) -> Result<ResolvedStudentSnapshot, AppError> {
    let students = state.student_lookup.by_ids(&[student_id]).await?;
    let student = students
        .into_iter()
        .find(|s| s.id == student_id)
        .ok_or_else(|| {
            AppError::bad_request_code("STUDENT_NOT_FOUND", "Data santri tidak ditemukan")
        })?;
    let directory = state.student_lookup.list_active_directory().await?;
    let classroom_id = directory
        .into_iter()
        .find(|entry| entry.id == student_id)
        .and_then(|entry| entry.active_classroom_id);
    let classroom_name = resolve_classroom_name(state, classroom_id).await?;
    Ok(ResolvedStudentSnapshot {
        user_id: student.user_id,
        nis: student.nis,
        classroom_id,
        classroom_name,
    })
}

async fn resolve_semester_id(
    state: &CounselingState,
    requested: Option<Uuid>,
) -> Result<Option<Uuid>, AppError> {
    match requested {
        Some(id) => Ok(Some(id)),
        None => Ok(state
            .academic_lookup
            .active_semester()
            .await?
            .map(|sem| sem.id)),
    }
}

fn pick_student_name(names: &HashMap<Uuid, String>, user_id: Uuid, fallback_nis: &str) -> String {
    let raw = names
        .get(&user_id)
        .map(String::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(fallback_nis);
    truncate_chars(raw, 150)
}

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    input: CreateIncidentInput,
) -> Result<IncidentDetailDto, AppError> {
    let validated = input.validate()?;
    let rule = resolve_rule_defaults(state, validated.ethics_rule_id).await?;
    let student = resolve_student_snapshot(state, validated.student_id).await?;
    let semester_id = resolve_semester_id(state, validated.semester_id).await?;
    let reported_by = validated.reported_by_user_id.unwrap_or(actor_uuid);
    let names = resolve_user_names(state, &[student.user_id, reported_by, actor_uuid]).await?;
    let student_name = pick_student_name(&names, student.user_id, &student.nis);
    let student_nis =
        (!student.nis.trim().is_empty()).then(|| truncate_chars(student.nis.trim(), 30));
    let severity = validated
        .severity
        .or_else(|| rule.as_ref().map(|r| r.severity))
        .unwrap_or(EthicsSeverity::Light);
    let points = validated
        .points
        .or_else(|| rule.as_ref().map(|r| r.points))
        .unwrap_or(0);
    let row = NewIncident::from_input(
        &validated,
        student.user_id,
        student_nis.as_deref(),
        &student_name,
        student.classroom_id,
        student.classroom_name.as_deref(),
        semester_id,
        severity,
        points,
        reported_by,
        actor_uuid,
    );
    let created = repo::commands::insert(&state.pool, &row).await?;
    let detail = map_incident_detail(created, Vec::new(), &names);
    write_incident_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.incident.created",
        "student_incident",
        detail.id,
        serde_json::to_value(&detail).ok(),
    )
    .await;
    Ok(detail)
}
