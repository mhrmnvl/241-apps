use super::{
    domain::{
        AcademicYearSetupDto, CopyAcademicYearSetupRequest, SetupCopyResultDto,
        SetupEnrollmentsDto, SetupPart, Years,
    },
    repo,
};
use crate::state::AcademicState;
use service_kit::error::AppError;

pub(super) async fn status(
    state: &AcademicState,
    years: Years,
) -> Result<AcademicYearSetupDto, AppError> {
    let mut conn = state.pool.acquire().await?;
    let semesters = repo::semesters(&mut conn, years).await?;
    let mut status = repo::status(&mut conn, years, &semesters).await?;
    drop(conn);
    let ids: Vec<_> = semesters.iter().map(|s| s.id).collect();
    match state
        .student_lookup
        .count_enrollments_by_semesters(&ids)
        .await
    {
        Ok(counts) => {
            let source = semesters
                .iter()
                .rev()
                .filter(|s| s.academic_year_id == years.source)
                .filter_map(|s| counts.get(&s.id).copied())
                .find(|&n| n > 0)
                .unwrap_or_default();
            let target = repo::first(&semesters, years.target)
                .and_then(|id| counts.get(&id).copied())
                .unwrap_or_default();
            status.enrollments = Some(SetupEnrollmentsDto { source, target });
        }
        Err(error) => tracing::warn!(%error,"Enrollment counts unavailable for year setup"),
    }
    Ok(status)
}

async fn teachers(
    state: &AcademicState,
    years: Years,
    part: SetupPart,
) -> Result<repo::Teachers, AppError> {
    if part == SetupPart::Curricula {
        return Ok(repo::Teachers::new());
    }
    let ids = repo::teacher_ids(&state.pool, years, part).await?;
    if ids.is_empty() {
        return Ok(repo::Teachers::new());
    }
    let employees = state.employee_lookup.list_employees_by_ids(&ids).await?;
    let users: Vec<_> = employees.iter().map(|employee| employee.user_id).collect();
    if part != SetupPart::Schedules {
        for &id in &users {
            state.profile_lookup.invalidate(id).await;
        }
    }
    let mut profiles = state.profile_lookup.find_by_user_ids(&users).await?;
    Ok(employees
        .into_iter()
        .filter_map(|employee| {
            profiles
                .remove(&employee.user_id)
                .map(|profile| (employee.id, profile))
        })
        .collect())
}

pub(super) async fn copy(
    state: &AcademicState,
    years: Years,
    input: &CopyAcademicYearSetupRequest,
) -> Result<SetupCopyResultDto, AppError> {
    let people = teachers(state, years, input.part).await?;
    let mut tx = state.pool.begin().await?;
    let result = repo::copy(&mut tx, years, input.part, &people).await?;
    if input.is_preview {
        tx.rollback().await?;
    } else {
        tx.commit().await?;
    }
    Ok(result)
}
