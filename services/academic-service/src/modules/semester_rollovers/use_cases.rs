use platform_core::error::AppError;

use super::domain::{
    RolloverSemesterInput, RolloverSummaryDto, validate_distinct_semesters, validate_semester_pair,
};
use super::repo;
use crate::state::AcademicState;

pub(crate) async fn execute(
    state: &AcademicState,
    input: RolloverSemesterInput,
) -> Result<RolloverSummaryDto, AppError> {
    validate_distinct_semesters(input.source_semester_id, input.target_semester_id)?;
    let (source, target) = tokio::try_join!(
        repo::find_live_semester(&state.pool, input.source_semester_id),
        repo::find_live_semester(&state.pool, input.target_semester_id),
    )?;
    let source = source.ok_or_else(|| {
        AppError::not_found(format!(
            "Source semester with ID {} not found",
            input.source_semester_id
        ))
    })?;
    let target = target.ok_or_else(|| {
        AppError::not_found(format!(
            "Target semester with ID {} not found",
            input.target_semester_id
        ))
    })?;
    validate_semester_pair(&source, &target)?;

    let local = repo::execute_local_rollover_tx(
        &state.pool,
        source.academic_year_id,
        input.source_semester_id,
        input.target_semester_id,
    )
    .await?;

    let enrollments = state
        .student_lookup
        .rollover_enrollments(
            input.source_semester_id,
            input.target_semester_id,
            &local.classroom_id_map,
        )
        .await?;

    Ok(RolloverSummaryDto {
        classrooms: local.classrooms,
        enrollments: enrollments.into(),
        supervisors: local.supervisors,
        teaching_assignments: local.teaching_assignments,
        schedules: local.schedules,
    })
}
