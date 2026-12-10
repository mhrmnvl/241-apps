use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::domain::{date_to_utc_midnight, parse_iso_date, validate_recap_range};
use super::domain_reports::{
    build_recap_rows, build_trend_points, degraded_gate_suggestions, map_gate_suggestions,
};
use super::dtos::{AttendanceRecapDto, AttendanceSuggestionsDto, AttendanceTrendDto};
use super::reports_repo;
use crate::platform::enrollment_lookup::EnrollmentSearchQuery;
use crate::state::AssessmentState;

const SUGGESTIONS_ROSTER_LIMIT: i64 = 1_000;

pub(crate) async fn get_attendance_recap(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    month: Option<i32>,
    year: Option<i32>,
) -> Result<Vec<AttendanceRecapDto>, AppError> {
    let date_range = validate_recap_range(month, year)?;
    let enrollments = state
        .enrollments
        .search(&EnrollmentSearchQuery {
            student_id: None,
            classroom_id: Some(classroom_id),
            semester_id: Some(semester_id),
            limit: None,
        })
        .await?;
    if enrollments.is_empty() {
        return Ok(Vec::new());
    }
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let student_names: HashMap<Uuid, String> = enrollments
        .into_iter()
        .map(|e| (e.id, e.student_name.unwrap_or_else(|| "-".to_owned())))
        .collect();
    let counts = reports_repo::find_recap_counts(&state.pool, &enrollment_ids, date_range).await?;
    Ok(build_recap_rows(&counts, &student_names))
}

pub(crate) async fn get_attendance_trend(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<AttendanceTrendDto>, AppError> {
    let enrollments = state
        .enrollments
        .search(&EnrollmentSearchQuery {
            student_id: None,
            classroom_id: Some(classroom_id),
            semester_id: Some(semester_id),
            limit: None,
        })
        .await?;
    if enrollments.is_empty() {
        return Ok(Vec::new());
    }
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let counts = reports_repo::find_trend_counts(&state.pool, &enrollment_ids).await?;
    Ok(build_trend_points(&counts))
}

pub(crate) async fn get_attendance_suggestions(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    date_raw: &str,
) -> Result<AttendanceSuggestionsDto, AppError> {
    let parsed_date = parse_iso_date(date_raw)?;
    let target_utc = date_to_utc_midnight(parsed_date)?;
    let date_label = date_raw.trim().to_owned();
    let roster = state
        .enrollments
        .list_by_classroom(
            classroom_id,
            Some(semester_id),
            Some(SUGGESTIONS_ROSTER_LIMIT),
        )
        .await?;
    let enrolled: Vec<(Uuid, Uuid)> = roster
        .into_iter()
        .filter_map(|e| e.student_user_id.map(|uid| (uid, e.id)))
        .collect();
    let user_ids: Vec<Uuid> = enrolled.iter().map(|(uid, _)| *uid).collect();
    match state
        .presence
        .find_by_users_and_date(&user_ids, target_utc)
        .await
    {
        Ok(gate) => Ok(map_gate_suggestions(date_label, &enrolled, &gate)),
        Err(err) => {
            tracing::warn!(
                classroom_id = %classroom_id,
                error = %err,
                "gate suggestions unavailable"
            );
            Ok(degraded_gate_suggestions(date_label, &enrolled))
        }
    }
}
