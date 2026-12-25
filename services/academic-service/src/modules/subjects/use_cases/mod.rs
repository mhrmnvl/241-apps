pub(crate) mod crud;

use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use platform_core::ids::unique_batch;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::subjects::domain::{
    SubjectAssignmentClassroomDto, SubjectAssignmentEmployeeDto, SubjectAssignmentEmployeeUserDto,
    SubjectDto, SubjectSummaryDto, SubjectTeachingAssignmentDto,
};
use crate::modules::subjects::repo;
use crate::shared::active_period::resolve_active_semester_id;
use crate::shared::person_refs::{EmployeePersonRef, UserProfileNameDto, resolve_employee_refs};
use crate::state::AcademicState;

fn to_employee_dto(employee: Option<&EmployeePersonRef>) -> SubjectAssignmentEmployeeDto {
    let nip = employee.and_then(|item| item.nip.clone());
    let user = employee.and_then(|item| {
        item.user
            .as_ref()
            .map(|u| SubjectAssignmentEmployeeUserDto {
                profile: UserProfileNameDto {
                    name: u.profile.name.clone(),
                },
            })
    });
    SubjectAssignmentEmployeeDto { nip, user }
}

pub(crate) async fn attach_active_assignments(
    state: &AcademicState,
    subjects: &mut [SubjectDto],
) -> Result<(), AppError> {
    if subjects.is_empty() {
        return Ok(());
    }
    let Some(semester_id) = resolve_active_semester_id(&state.pool).await? else {
        return Ok(());
    };
    let subject_ids: Vec<Uuid> = subjects.iter().map(|subject| subject.id).collect();
    let rows =
        repo::list_active_assignments_for_subjects(&state.pool, &subject_ids, semester_id).await?;
    if rows.is_empty() {
        return Ok(());
    }
    let mut seen = HashSet::with_capacity(rows.len());
    let employee_ids: Vec<Uuid> = rows
        .iter()
        .map(|row| row.employee_id)
        .filter(|id| seen.insert(*id))
        .collect();
    let employees = resolve_employee_refs(
        &employee_ids,
        state.employee_lookup.as_ref(),
        state.profile_lookup.as_ref(),
    )
    .await?;
    let mut by_subject: HashMap<Uuid, Vec<SubjectTeachingAssignmentDto>> =
        HashMap::with_capacity(subjects.len());
    for row in rows {
        let dto = SubjectTeachingAssignmentDto {
            id: row.id,
            employee_id: row.employee_id,
            classroom: SubjectAssignmentClassroomDto {
                id: row.classroom_id,
                name: row.classroom_name,
            },
            employee: to_employee_dto(employees.get(&row.employee_id)),
        };
        by_subject.entry(row.subject_id).or_default().push(dto);
    }
    for subject in subjects {
        if let Some(assignments) = by_subject.remove(&subject.id) {
            subject.count.teaching_assignments =
                i64::try_from(assignments.len()).unwrap_or(i64::MAX);
            subject.teaching_assignments = assignments;
        }
    }
    Ok(())
}

pub(crate) async fn list_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<SubjectSummaryDto>, AppError> {
    let unique = unique_batch(ids)?;
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    repo::list_summaries_by_ids(pool, &unique).await
}
