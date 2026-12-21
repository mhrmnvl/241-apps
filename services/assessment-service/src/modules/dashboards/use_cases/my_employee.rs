use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::filter_ungraded_assessments;
use super::super::dtos::{
    DashboardLessonDto, DashboardSupervisedClassroomDto, DashboardTeachingLoadDto,
    DashboardUngradedAssessmentDto, MyEmployeeDashboardDto,
};
use super::super::repo;
use crate::platform::academic_lookup::LessonScope;
use crate::state::AssessmentState;

pub(super) async fn load_employee_half(
    state: &AssessmentState,
    employee_id: Option<Uuid>,
    semester_id: Option<Uuid>,
    day: Option<&str>,
) -> Result<Option<MyEmployeeDashboardDto>, AppError> {
    let Some(employee_id) = employee_id else {
        return Ok(None);
    };
    let (lessons, load, supervised, (ungraded, ungraded_total, unsubmitted_count)) = tokio::try_join!(
        find_teaching_lessons(state, employee_id, day),
        find_teaching_load(state, employee_id, semester_id),
        find_supervised_classrooms(state, employee_id, semester_id),
        find_ungraded_assessments(state, employee_id, semester_id),
    )?;
    Ok(Some(MyEmployeeDashboardDto {
        today_lessons: lessons,
        load,
        supervised_classrooms: supervised,
        ungraded_assessments: ungraded,
        ungraded_total,
        unsubmitted_count,
    }))
}

async fn find_teaching_lessons(
    state: &AssessmentState,
    employee_id: Uuid,
    day: Option<&str>,
) -> Result<Vec<DashboardLessonDto>, AppError> {
    let Some(day) = day else {
        return Ok(Vec::new());
    };
    let rows = state
        .academic
        .list_lessons(LessonScope::Employee(employee_id), day)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| DashboardLessonDto {
            id: row.id,
            start_time: row.start_time,
            end_time: row.end_time,
            subject_name: row.subject_name,
            classroom_code: Some(row.classroom_code),
            classroom_grade_name: row.classroom_grade_name,
            employee_name: None,
            room: row.room,
        })
        .collect())
}

async fn find_teaching_load(
    state: &AssessmentState,
    employee_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<DashboardTeachingLoadDto, AppError> {
    let Some(semester_id) = semester_id else {
        return Ok(DashboardTeachingLoadDto::default());
    };
    let load = state
        .academic
        .summarize_teaching_load(employee_id, semester_id)
        .await?;
    Ok(DashboardTeachingLoadDto {
        classroom_count: load.classroom_count,
        subject_count: load.subject_count,
    })
}

async fn find_supervised_classrooms(
    state: &AssessmentState,
    employee_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Vec<DashboardSupervisedClassroomDto>, AppError> {
    let Some(semester_id) = semester_id else {
        return Ok(Vec::new());
    };
    let classrooms = state
        .academic
        .list_supervised_classrooms(employee_id, semester_id)
        .await?;
    if classrooms.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = classrooms.iter().map(|c| c.id).collect();
    let counts: HashMap<Uuid, i64> = state
        .enrollments
        .count_by_classrooms(&ids, semester_id)
        .await?
        .into_iter()
        .map(|c| (c.classroom_id, c.count))
        .collect();
    Ok(classrooms
        .into_iter()
        .map(|cls| DashboardSupervisedClassroomDto {
            student_count: counts.get(&cls.id).copied().unwrap_or(0),
            id: cls.id,
            code: cls.code,
            name: cls.name,
        })
        .collect())
}

async fn find_ungraded_assessments(
    state: &AssessmentState,
    employee_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<(Vec<DashboardUngradedAssessmentDto>, i64, i64), AppError> {
    let Some(semester_id) = semester_id else {
        return Ok((Vec::new(), 0, 0));
    };
    let assignments = state
        .academic
        .list_teaching_assignments_by_employee(employee_id, semester_id)
        .await?;
    if assignments.is_empty() {
        return Ok((Vec::new(), 0, 0));
    }
    let ta_ids: Vec<Uuid> = assignments.iter().map(|a| a.id).collect();
    let (items, submitted_count) = tokio::try_join!(
        repo::list_employee_item_counts(&state.pool, &ta_ids),
        repo::count_submitted_assignments(&state.pool, &ta_ids),
    )?;
    let total_assignments = i64::try_from(ta_ids.len()).unwrap_or(i64::MAX);
    let unsubmitted_count = (total_assignments - submitted_count).max(0);
    if items.is_empty() {
        return Ok((Vec::new(), 0, unsubmitted_count));
    }
    let classroom_ids: Vec<Uuid> = assignments.iter().map(|a| a.classroom_id).collect();
    let counts: HashMap<Uuid, i64> = state
        .enrollments
        .count_by_classrooms(&classroom_ids, semester_id)
        .await?
        .into_iter()
        .map(|c| (c.classroom_id, c.count))
        .collect();
    let by_ta: HashMap<Uuid, _> = assignments.into_iter().map(|a| (a.id, a)).collect();
    let candidates = items
        .into_iter()
        .filter_map(|item| {
            let ta = by_ta.get(&item.teaching_assignment_id)?;
            Some(DashboardUngradedAssessmentDto {
                id: item.id,
                name: item.name,
                subject_name: ta.subject_name.clone(),
                classroom_code: ta.classroom_code.clone(),
                graded_count: item.graded_count,
                student_count: counts.get(&ta.classroom_id).copied().unwrap_or(0),
            })
        })
        .collect();
    let (ungraded, total) = filter_ungraded_assessments(candidates);
    Ok((ungraded, total, unsubmitted_count))
}
