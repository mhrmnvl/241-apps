use std::collections::HashMap;

use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use uuid::Uuid;

use super::access::ensure_can_read_classrooms;
use super::domain::{date_to_utc_midnight, parse_iso_date, validate_recap_range};
use super::domain_reports::{
    build_recap_rows, build_trend_points, class_percentage, degraded_gate_suggestions,
    map_gate_suggestions,
};
use super::dto::{AttendanceSuggestionsDto, AttendanceTrendDto, ClassAttendanceRecapDto};
use super::reports_repo;
use crate::clients::enrollment_lookup::{EnrollmentSearchQuery, EnrollmentSummary};
use crate::state::AssessmentState;

const SUGGESTIONS_ROSTER_LIMIT: i64 = 1_000;
const MAX_SEMESTER_ENROLLMENTS: u16 = 2_000;

async fn find_enrollments(
    state: &AssessmentState,
    classroom_ids: &[Uuid],
    semester_id: Uuid,
) -> Result<Vec<EnrollmentSummary>, AppError> {
    let only_classroom = match classroom_ids {
        [id] => Some(*id),
        _ => None,
    };
    let mut found = state
        .enrollments
        .search(&EnrollmentSearchQuery {
            student_id: None,
            classroom_id: only_classroom,
            semester_id: Some(semester_id),
            limit: Some(MAX_SEMESTER_ENROLLMENTS.into()),
        })
        .await?;
    if found.len() >= usize::from(MAX_SEMESTER_ENROLLMENTS) {
        return Err(AppError::bad_request("TOO_MANY_ROWS").with("max", MAX_SEMESTER_ENROLLMENTS));
    }
    found.retain(|enrollment| classroom_ids.contains(&enrollment.classroom_id));
    Ok(found)
}

pub(crate) async fn get_attendance_recap(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_ids: &[Uuid],
    semester_id: Uuid,
    month: Option<i32>,
    year: Option<i32>,
) -> Result<ClassAttendanceRecapDto, AppError> {
    let date_range = validate_recap_range(month, year)?;
    ensure_can_read_classrooms(state, user, classroom_ids, semester_id).await?;
    let enrollments = find_enrollments(state, classroom_ids, semester_id).await?;
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let classroom_order: HashMap<Uuid, Option<usize>> = enrollments
        .iter()
        .map(|e| {
            (
                e.id,
                classroom_ids.iter().position(|id| *id == e.classroom_id),
            )
        })
        .collect();
    let student_names: HashMap<Uuid, String> = enrollments
        .into_iter()
        .map(|e| (e.id, e.student_name.unwrap_or_else(|| "-".to_owned())))
        .collect();
    let counts = reports_repo::find_recap_counts(&state.pool, &enrollment_ids, date_range).await?;
    let mut rows = build_recap_rows(&counts, &student_names);
    rows.sort_by_key(|row| classroom_order.get(&row.enrollment_id).copied().flatten());
    Ok(ClassAttendanceRecapDto {
        class_percentage: class_percentage(&rows),
        students: rows,
    })
}

pub(crate) async fn get_attendance_trend(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_ids: &[Uuid],
    semester_id: Uuid,
) -> Result<Vec<AttendanceTrendDto>, AppError> {
    ensure_can_read_classrooms(state, user, classroom_ids, semester_id).await?;
    let enrollments = find_enrollments(state, classroom_ids, semester_id).await?;
    if enrollments.is_empty() {
        return Ok(Vec::new());
    }
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let counts = reports_repo::find_trend_counts(&state.pool, &enrollment_ids).await?;
    Ok(build_trend_points(&counts))
}

pub(crate) async fn get_attendance_suggestions(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Uuid,
    date_raw: &str,
) -> Result<AttendanceSuggestionsDto, AppError> {
    let parsed_date = parse_iso_date(date_raw)?;
    let target_utc = date_to_utc_midnight(parsed_date)?;
    ensure_can_read_classrooms(state, user, &[classroom_id], semester_id).await?;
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
