use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::context_map::{map_structure, map_subject, map_supervisor};
use crate::modules::classrooms::domain::context::ClassroomContextDto;
use crate::modules::classrooms::domain::{ClassroomSupervisorInlineDto, clamp_subject_limit};
use crate::modules::classrooms::repo::context_queries::{
    ContextStructureRow, ContextSubjectRow, ContextSupervisorRow,
};
use crate::modules::classrooms::repo::{SupervisorRow, context_queries, queries};
use crate::shared::active_period::resolve_active_semester_id;
use crate::shared::person_refs::{resolve_employee_refs, resolve_student_refs};
use crate::state::AcademicState;

fn collect_employee_ids(
    inline_supervisors: &[SupervisorRow],
    supervisor: Option<&ContextSupervisorRow>,
    subjects: &[ContextSubjectRow],
) -> Vec<Uuid> {
    let mut ids = Vec::with_capacity(inline_supervisors.len() + subjects.len() + 1);
    ids.extend(inline_supervisors.iter().map(|row| row.employee_id));
    if let Some(sup) = supervisor {
        ids.push(sup.employee_id);
    }
    ids.extend(subjects.iter().map(|subject| subject.employee_id));
    ids
}

fn collect_student_ids(structure: Option<&ContextStructureRow>) -> Vec<Uuid> {
    let Some(row) = structure else {
        return Vec::new();
    };
    [
        row.president_id,
        row.vice_president_id,
        row.secretary_id,
        row.treasurer_id,
    ]
    .into_iter()
    .flatten()
    .collect()
}

async fn load_active_supervisors(
    pool: &PgPool,
    classroom_id: Uuid,
    active_semester: Option<Uuid>,
) -> Result<Vec<SupervisorRow>, AppError> {
    let Some(semester_id) = active_semester else {
        return Ok(Vec::new());
    };
    queries::list_supervisors_for_classrooms(pool, &[classroom_id], semester_id).await
}

pub(crate) async fn get_classroom_context(
    state: &AcademicState,
    id: Uuid,
    semester_id: Option<Uuid>,
    subject_limit: Option<i64>,
) -> Result<Option<ClassroomContextDto>, AppError> {
    let Some(mut classroom) = queries::find_by_id_optional(&state.pool, id).await? else {
        return Ok(None);
    };
    let active_semester = resolve_active_semester_id(&state.pool).await?;
    let resolved_semester = semester_id.or(active_semester);
    let limit = clamp_subject_limit(subject_limit);

    let (inline_sups, structure_row, supervisor_row, subject_rows) = tokio::try_join!(
        load_active_supervisors(&state.pool, id, active_semester),
        context_queries::find_context_structure(&state.pool, id, resolved_semester),
        context_queries::find_context_supervisor(&state.pool, id, resolved_semester),
        context_queries::list_context_subjects(&state.pool, id, resolved_semester, limit),
    )?;

    let employee_ids = collect_employee_ids(&inline_sups, supervisor_row.as_ref(), &subject_rows);
    let student_ids = collect_student_ids(structure_row.as_ref());
    let (employees, students) = tokio::try_join!(
        resolve_employee_refs(
            &employee_ids,
            state.employee_lookup.as_ref(),
            state.profile_lookup.as_ref(),
        ),
        resolve_student_refs(
            &student_ids,
            state.student_lookup.as_ref(),
            state.profile_lookup.as_ref(),
        ),
    )?;

    classroom.classroom_supervisors = inline_sups
        .into_iter()
        .map(|row| ClassroomSupervisorInlineDto {
            id: row.id,
            classroom_id: row.classroom_id,
            employee_id: row.employee_id,
            semester_id: row.semester_id,
            employee: employees.get(&row.employee_id).cloned(),
        })
        .collect();

    Ok(Some(ClassroomContextDto {
        classroom,
        structure: structure_row.map(|row| map_structure(row, &students)),
        supervisor: supervisor_row.map(|row| map_supervisor(row, &employees)),
        subjects: subject_rows
            .into_iter()
            .map(|row| map_subject(row, &employees))
            .collect(),
    }))
}
