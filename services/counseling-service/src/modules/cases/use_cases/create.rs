use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use uuid::Uuid;

use crate::modules::cases::domain::{CaseStatus, CreateCaseInput, resolve_closed_on_on_create};
use crate::modules::cases::repo;
use crate::modules::cases::repo::NewCase;
use crate::modules::cases::use_cases::dto::{CaseDetailDto, map_case_detail};
use crate::modules::cases::use_cases::{
    build_case_audit_meta, resolve_user_names, write_case_audit,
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
    input: CreateCaseInput,
) -> Result<CaseDetailDto, AppError> {
    let validated = input.validate()?;
    let student = resolve_student_snapshot(state, validated.student_id).await?;
    let semester_id = resolve_semester_id(state, validated.semester_id).await?;
    let mut name_ids = vec![student.user_id];
    if let Some(counselor_id) = validated.assigned_counselor_user_id {
        name_ids.push(counselor_id);
    }
    let names = resolve_user_names(state, &name_ids).await?;
    let student_name = pick_student_name(&names, student.user_id, &student.nis);
    let student_nis =
        (!student.nis.trim().is_empty()).then(|| truncate_chars(student.nis.trim(), 30));
    let today = today_jakarta(&state.tz);
    let opened_on = validated.opened_on.unwrap_or(today);
    let status = validated.status.unwrap_or(CaseStatus::Open);
    let closed_on = resolve_closed_on_on_create(status, validated.closed_on, today);
    let incident_ids = validated.incident_ids.as_deref().unwrap_or(&[]);

    let row = NewCase::from_input(
        &validated,
        student.user_id,
        student_nis.as_deref(),
        &student_name,
        student.classroom_id,
        student.classroom_name.as_deref(),
        semester_id,
        opened_on,
        closed_on,
        actor_uuid,
    );
    let created = repo::commands::insert_case(&state.pool, &row, incident_ids).await?;
    write_case_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.case.created",
        "counseling_case",
        created.id,
        Some(build_case_audit_meta(&created)),
    )
    .await;
    let linked = repo::queries::list_linked_incidents(&state.pool, created.id).await?;
    Ok(map_case_detail(created, linked, &names))
}
