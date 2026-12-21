use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use uuid::Uuid;

use super::super::domain::{
    ENROLLMENT_SCAN_LIMIT, build_score_completeness, group_classroom_item_counts,
    institution_attendance_from_counts,
};
use super::super::dtos::{
    DashboardSemesterDto, InstitutionDashboardDto, InstitutionExamScoresDto, ScoreCompletenessDto,
};
use super::super::repo;
use crate::platform::enrollment_lookup::EnrollmentSearchQuery;
use crate::state::AssessmentState;

pub(crate) async fn get_institution_dashboard(
    state: &AssessmentState,
) -> Result<InstitutionDashboardDto, AppError> {
    let today = today_jakarta(&state.tz);
    let active_semester = state.academic.find_active_semester().await?;
    let semester_id = active_semester.as_ref().map(|s| s.id);
    let (score_completeness, attendance_rows, exam_scores) = tokio::try_join!(
        load_score_completeness(state, semester_id),
        repo::count_attendance_distinct_on(&state.pool, today),
        load_report_card_counts(state, semester_id),
    )?;
    let semester = active_semester.map(|sem| DashboardSemesterDto {
        id: sem.id,
        name: sem.type_name.unwrap_or_default(),
        academic_year_name: sem.academic_year_name,
    });
    Ok(InstitutionDashboardDto {
        semester,
        score_completeness,
        attendance_today: institution_attendance_from_counts(today, &attendance_rows),
        exam_scores,
    })
}

async fn load_score_completeness(
    state: &AssessmentState,
    semester_id: Option<Uuid>,
) -> Result<Vec<ScoreCompletenessDto>, AppError> {
    let Some(semester_id) = semester_id else {
        return Ok(Vec::new());
    };
    let items = repo::list_active_item_filled_counts(&state.pool).await?;
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let ta_ids: Vec<Uuid> = items.iter().map(|&(ta_id, _)| ta_id).collect();
    let assignments = state.academic.list_teaching_assignments(&ta_ids).await?;
    let grouped = group_classroom_item_counts(&items, &assignments, semester_id);
    if grouped.is_empty() {
        return Ok(Vec::new());
    }
    let classroom_ids: Vec<Uuid> = grouped.keys().copied().collect();
    let (counts, classrooms) = tokio::try_join!(
        state
            .enrollments
            .count_by_classrooms(&classroom_ids, semester_id),
        state.academic.list_classrooms(&classroom_ids),
    )?;
    let student_counts: HashMap<Uuid, i64> = counts
        .into_iter()
        .map(|row| (row.classroom_id, row.count))
        .collect();
    let classroom_names: HashMap<Uuid, String> = classrooms
        .into_iter()
        .map(|room| (room.id, room.name.or(room.code).unwrap_or_default()))
        .collect();
    Ok(build_score_completeness(
        &grouped,
        &student_counts,
        &classroom_names,
    ))
}

async fn load_report_card_counts(
    state: &AssessmentState,
    semester_id: Option<Uuid>,
) -> Result<InstitutionExamScoresDto, AppError> {
    let Some(semester_id) = semester_id else {
        return Ok(InstitutionExamScoresDto::default());
    };
    let enrollments = state
        .enrollments
        .search(&EnrollmentSearchQuery {
            semester_id: Some(semester_id),
            limit: Some(ENROLLMENT_SCAN_LIMIT),
            ..Default::default()
        })
        .await?;
    let enr_ids: Vec<Uuid> = enrollments.into_iter().map(|e| e.id).collect();
    repo::count_report_cards(&state.pool, &enr_ids).await
}
