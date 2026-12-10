use std::collections::HashMap;

use uuid::Uuid;

use crate::modules::dashboard::domain::{AcademicYearScope, pick_target_semester};
use crate::platform::academic_lookup::{ClassroomListQuery, ClassroomRef};
use crate::platform::student_lookup::{
    EnrollmentSearchQuery, StudentLookupRef, StudentSearchQuery, StudentStatusFilter,
};
use crate::state::FinanceState;

const LOOKUP_LIMIT: i64 = 1000;

pub(super) struct DashboardDirectory {
    pub students_by_user_id: HashMap<Uuid, StudentLookupRef>,
    pub classroom_by_user_id: HashMap<Uuid, ClassroomRef>,
}

pub(super) async fn resolve_academic_year_id(
    state: &FinanceState,
    scope: &AcademicYearScope,
) -> Option<Uuid> {
    match scope {
        AcademicYearScope::All => None,
        AcademicYearScope::Specific(id) => Some(*id),
        AcademicYearScope::ActiveDefault => {
            match state.academic_lookup.active_academic_year().await {
                Ok(active) => active.map(|ay| ay.id),
                Err(err) => {
                    tracing::warn!(error = %err, "active academic year lookup failed for dashboard");
                    None
                }
            }
        }
    }
}

pub(super) async fn load_directory_fail_soft(
    state: &FinanceState,
    resolved_academic_year_id: Option<Uuid>,
) -> DashboardDirectory {
    let mut students_by_user_id: HashMap<Uuid, StudentLookupRef> = HashMap::new();
    let mut students_by_id: HashMap<Uuid, StudentLookupRef> = HashMap::new();

    let all_students_query = StudentSearchQuery {
        limit: Some(LOOKUP_LIMIT),
        ..StudentSearchQuery::default()
    };
    let alumni_query = StudentSearchQuery {
        status: Some(StudentStatusFilter::Graduated),
        limit: Some(LOOKUP_LIMIT),
        ..StudentSearchQuery::default()
    };
    let classrooms_query = ClassroomListQuery {
        academic_year_id: resolved_academic_year_id,
        grade_id: None,
    };
    let (students_res, alumni_res, semesters_res, classrooms_res) = tokio::join!(
        state.student_lookup.search_students(&all_students_query),
        state.student_lookup.search_students(&alumni_query),
        state.academic_lookup.list_semesters(),
        state.academic_lookup.list_classrooms(&classrooms_query),
    );

    ingest_students(students_res, &mut students_by_user_id, &mut students_by_id);
    ingest_students(alumni_res, &mut students_by_user_id, &mut students_by_id);

    let classrooms_by_id: HashMap<Uuid, ClassroomRef> = classrooms_res
        .unwrap_or_else(|err| {
            tracing::warn!(error = %err, "classroom lookup failed for dashboard");
            Vec::new()
        })
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let semesters = semesters_res.unwrap_or_else(|err| {
        tracing::warn!(error = %err, "semester lookup failed for dashboard");
        Vec::new()
    });

    let classroom_by_user_id = load_classroom_map(
        state,
        &semesters,
        resolved_academic_year_id,
        &classrooms_by_id,
        &students_by_id,
    )
    .await;

    DashboardDirectory {
        students_by_user_id,
        classroom_by_user_id,
    }
}

async fn load_classroom_map(
    state: &FinanceState,
    semesters: &[crate::platform::academic_lookup::SemesterRef],
    resolved_academic_year_id: Option<Uuid>,
    classrooms_by_id: &HashMap<Uuid, ClassroomRef>,
    students_by_id: &HashMap<Uuid, StudentLookupRef>,
) -> HashMap<Uuid, ClassroomRef> {
    let mut classroom_by_user_id = HashMap::new();
    let Some(target_semester) = pick_target_semester(semesters, resolved_academic_year_id) else {
        return classroom_by_user_id;
    };
    if classrooms_by_id.is_empty() {
        return classroom_by_user_id;
    }
    let enrollments = match state
        .student_lookup
        .search_enrollments(&EnrollmentSearchQuery {
            semester_id: Some(target_semester.id),
            limit: Some(LOOKUP_LIMIT),
            ..EnrollmentSearchQuery::default()
        })
        .await
    {
        Ok(list) => list,
        Err(err) => {
            tracing::warn!(error = %err, "enrollment lookup failed for dashboard");
            return classroom_by_user_id;
        }
    };
    for enrollment in enrollments {
        if enrollment.status.as_deref().is_some_and(|s| s != "ACTIVE") {
            continue;
        }
        let Some(classroom) = classrooms_by_id.get(&enrollment.classroom_id) else {
            continue;
        };
        let user_id = enrollment.student_user_id.or_else(|| {
            students_by_id
                .get(&enrollment.student_id)
                .map(|s| s.user_id)
        });
        if let Some(uid) = user_id {
            classroom_by_user_id
                .entry(uid)
                .or_insert_with(|| classroom.clone());
        }
    }
    classroom_by_user_id
}

fn ingest_students(
    result: Result<Vec<StudentLookupRef>, platform_core::error::AppError>,
    by_user_id: &mut HashMap<Uuid, StudentLookupRef>,
    by_id: &mut HashMap<Uuid, StudentLookupRef>,
) {
    match result {
        Ok(list) => {
            for student in list {
                by_id.insert(student.id, student.clone());
                by_user_id.insert(student.user_id, student);
            }
        }
        Err(err) => {
            tracing::warn!(error = %err, "student lookup failed for dashboard");
        }
    }
}
