use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use uuid::Uuid;

use crate::modules::gate_passes::domain::CreateGatePassInput;
use crate::modules::gate_passes::repo::{self, NewGatePass};
use crate::modules::gate_passes::use_cases::{
    GatePassDto, map_gate_pass_dto, resolve_user_names, write_gate_pass_audit,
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
    input: CreateGatePassInput,
) -> Result<GatePassDto, AppError> {
    let validated = input.validate()?;
    let student = resolve_student_snapshot(state, validated.student_id).await?;
    let semester_id = resolve_semester_id(state, validated.semester_id).await?;
    let names = resolve_user_names(state, &[student.user_id, actor_uuid]).await?;
    let student_name = pick_student_name(&names, student.user_id, &student.nis);
    let student_nis =
        (!student.nis.trim().is_empty()).then(|| truncate_chars(student.nis.trim(), 30));
    let pass_date = validated
        .pass_date
        .unwrap_or_else(|| today_jakarta(&state.tz));
    let row = NewGatePass {
        student_id: validated.student_id,
        student_user_id: student.user_id,
        student_nis_snapshot: student_nis.as_deref(),
        student_name_snapshot: &student_name,
        classroom_id: student.classroom_id,
        classroom_name_snapshot: student.classroom_name.as_deref(),
        semester_id,
        pass_date,
        direction: validated.direction,
        reason_category: validated.reason_category,
        reason: &validated.reason,
        departure_time: &validated.departure_time,
        expected_return_time: validated.expected_return_time.as_deref(),
        pickup_person_name: validated.pickup_person_name.as_deref(),
        pickup_person_relation: validated.pickup_person_relation.as_deref(),
        status: validated.direction.initial_status(),
        approved_by_user_id: actor_uuid,
        notes: validated.notes.as_deref(),
    };
    let created = repo::commands::insert_gate_pass(&state.pool, &row).await?;
    let dto = map_gate_pass_dto(created, &names);
    write_gate_pass_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.gate_pass.created",
        dto.id,
        serde_json::to_value(&dto).ok(),
    )
    .await;
    Ok(dto)
}
