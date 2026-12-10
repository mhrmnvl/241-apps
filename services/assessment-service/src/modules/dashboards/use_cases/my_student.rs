use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{LATEST_SCORE_LIMIT, attendance_recap_from_counts};
use super::super::dtos::{
    DashboardAttendanceRecapDto, DashboardClassroomDto, DashboardLessonDto, DashboardReportCardDto,
    DashboardScoreDto, MyStudentDashboardDto,
};
use super::super::repo;
use crate::platform::academic_lookup::LessonScope;
use crate::platform::enrollment_lookup::EnrollmentSearchQuery;
use crate::state::AssessmentState;

pub(super) async fn load_student_half(
    state: &AssessmentState,
    student_id: Option<Uuid>,
    semester_id: Option<Uuid>,
    day: Option<&str>,
) -> Result<Option<MyStudentDashboardDto>, AppError> {
    let Some(student_id) = student_id else {
        return Ok(None);
    };
    let enrolled = match semester_id {
        Some(sem_id) => find_enrolled_classroom(state, student_id, sem_id).await?,
        None => None,
    };
    let (enr_id, classroom) = match enrolled {
        Some((id, cls)) => (Some(id), Some(cls)),
        None => (None, None),
    };
    let classroom_id = classroom.as_ref().map(|c| c.id);
    let (lessons, attendance, latest_scores, latest_report_card) = tokio::try_join!(
        find_classroom_lessons(state, classroom_id, day),
        summarize_student_attendance(state, enr_id),
        find_latest_scores(state, enr_id),
        find_latest_published_report_card(state, student_id),
    )?;
    Ok(Some(MyStudentDashboardDto {
        classroom,
        today_lessons: lessons,
        attendance,
        latest_scores,
        latest_report_card,
    }))
}

async fn find_enrolled_classroom(
    state: &AssessmentState,
    student_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<(Uuid, DashboardClassroomDto)>, AppError> {
    let Some(enrollment) = state
        .enrollments
        .find_active_by_student(student_id, Some(semester_id))
        .await?
    else {
        return Ok(None);
    };
    let Some(classroom) = state
        .academic
        .list_classrooms(&[enrollment.classroom_id])
        .await?
        .into_iter()
        .find(|c| c.id == enrollment.classroom_id)
    else {
        return Ok(None);
    };
    Ok(Some((
        enrollment.id,
        DashboardClassroomDto {
            id: classroom.id,
            code: classroom.code.unwrap_or_default(),
            name: classroom.name,
        },
    )))
}

async fn find_classroom_lessons(
    state: &AssessmentState,
    classroom_id: Option<Uuid>,
    day: Option<&str>,
) -> Result<Vec<DashboardLessonDto>, AppError> {
    let (Some(classroom_id), Some(day)) = (classroom_id, day) else {
        return Ok(Vec::new());
    };
    let rows = state
        .academic
        .list_lessons(LessonScope::Classroom(classroom_id), day)
        .await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let user_ids: Vec<Uuid> = rows.iter().filter_map(|r| r.employee_user_id).collect();
    let profiles = state.profiles.find_by_user_ids(&user_ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| DashboardLessonDto {
            id: row.id,
            start_time: row.start_time,
            end_time: row.end_time,
            subject_name: row.subject_name,
            classroom_code: None,
            classroom_grade_name: None,
            employee_name: row
                .employee_user_id
                .and_then(|uid| profiles.get(&uid).map(|p| p.name.clone())),
            room: row.room,
        })
        .collect())
}

async fn summarize_student_attendance(
    state: &AssessmentState,
    enrollment_id: Option<Uuid>,
) -> Result<DashboardAttendanceRecapDto, AppError> {
    let Some(enrollment_id) = enrollment_id else {
        return Ok(DashboardAttendanceRecapDto::default());
    };
    let rows = repo::summarize_attendance(&state.pool, enrollment_id).await?;
    Ok(attendance_recap_from_counts(&rows))
}

async fn find_latest_scores(
    state: &AssessmentState,
    enrollment_id: Option<Uuid>,
) -> Result<Vec<DashboardScoreDto>, AppError> {
    let Some(enrollment_id) = enrollment_id else {
        return Ok(Vec::new());
    };
    let rows = repo::find_latest_scores(&state.pool, enrollment_id, LATEST_SCORE_LIMIT).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ta_ids: Vec<Uuid> = rows.iter().map(|r| r.teaching_assignment_id).collect();
    let assignments = state.academic.list_teaching_assignments(&ta_ids).await?;
    let subjects: HashMap<Uuid, String> = assignments
        .into_iter()
        .map(|a| (a.id, a.subject_name))
        .collect();
    Ok(rows
        .into_iter()
        .map(|row| DashboardScoreDto {
            id: row.id,
            subject_name: subjects
                .get(&row.teaching_assignment_id)
                .cloned()
                .unwrap_or_default(),
            assessment_name: row.assessment_name,
            score: row.adjusted_score.or(row.score),
            max_score: row.max_score,
        })
        .collect())
}

async fn find_latest_published_report_card(
    state: &AssessmentState,
    student_id: Uuid,
) -> Result<Option<DashboardReportCardDto>, AppError> {
    let enrollments = state
        .enrollments
        .search(&EnrollmentSearchQuery {
            student_id: Some(student_id),
            ..Default::default()
        })
        .await?;
    if enrollments.is_empty() {
        return Ok(None);
    }
    let enr_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let Some(card) = repo::find_latest_published_report_card(&state.pool, &enr_ids).await? else {
        return Ok(None);
    };
    let Some(enr) = enrollments.iter().find(|e| e.id == card.enrollment_id) else {
        return Ok(Some(DashboardReportCardDto {
            id: card.id,
            semester_name: String::new(),
        }));
    };
    let sem = state
        .academic
        .list_semesters(&[enr.semester_id])
        .await?
        .into_iter()
        .next();
    Ok(Some(DashboardReportCardDto {
        id: card.id,
        semester_name: sem.and_then(|s| s.type_name).unwrap_or_default(),
    }))
}
