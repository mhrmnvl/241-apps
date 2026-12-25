use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    AcademicClient, AcademicSettingSummary, ExtracurricularRoster, LessonScope, PassingScoreQuery,
    ResolvedPassingScore, ScheduleRef, StudentAchievement, SubjectPlacementRef,
    TeachingAssignmentDetail, TeachingLoad, TimetableLesson,
};
use crate::provider::with_query;
use crate::{MAX_BATCH_IDS, fetch_in_batches};

#[derive(Serialize)]
struct PassingScores {
    queries: Vec<PassingScoreQuery>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Achievements {
    semester_id: Uuid,
    enrollment_ids: Vec<Uuid>,
}

#[derive(Deserialize)]
struct Exists {
    exists: bool,
}

#[derive(Deserialize)]
struct Found {
    id: Uuid,
}

impl AcademicClient {
    pub async fn settings(&self) -> Result<Option<AcademicSettingSummary>, AppError> {
        self.provider.get("/academic-settings/summary").await
    }

    pub async fn passing_scores(
        &self,
        queries: &[PassingScoreQuery],
    ) -> Result<Vec<ResolvedPassingScore>, AppError> {
        fetch_in_batches(queries, MAX_BATCH_IDS, |queries| {
            self.provider.post(
                "/curriculum-subjects/passing-scores",
                PassingScores { queries },
            )
        })
        .await
    }

    pub async fn teaching_assignment_exists(
        &self,
        id: Uuid,
        employee_id: Option<Uuid>,
    ) -> Result<bool, AppError> {
        let path = with_query(
            &format!("/teaching-assignments/{id}/exists"),
            &[("employeeId", employee_id.map(|id| id.to_string()))],
        );
        let answer: Exists = self.provider.get(&path).await?;
        Ok(answer.exists)
    }

    pub async fn teaching_assignments_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError> {
        self.provider
            .by_ids_nested("/teaching-assignments/by-ids", ids)
            .await
    }

    pub async fn find_teaching_assignment(
        &self,
        classroom_id: Uuid,
        subject_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<Uuid>, AppError> {
        let path = format!(
            "/teaching-assignments/find?classroomId={classroom_id}&subjectId={subject_id}&semesterId={semester_id}"
        );
        let found: Option<Found> = self.provider.get(&path).await?;
        Ok(found.map(|assignment| assignment.id))
    }

    pub async fn teaching_assignments_of_employee(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError> {
        let path = format!(
            "/teaching-assignments/by-employee?employeeId={employee_id}&semesterId={semester_id}"
        );
        self.provider.get_nested(&path).await
    }

    pub async fn teaching_assignments_of_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError> {
        let path = format!(
            "/teaching-assignments/by-classroom?classroomId={classroom_id}&semesterId={semester_id}"
        );
        self.provider.get_nested(&path).await
    }

    pub async fn teaching_load(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<TeachingLoad, AppError> {
        let path =
            format!("/teaching-assignments/load?employeeId={employee_id}&semesterId={semester_id}");
        self.provider.get(&path).await
    }

    pub async fn teaching_employee_ids(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError> {
        let path = format!("/teaching-assignments/employee-ids?academicYearId={academic_year_id}");
        self.provider.get(&path).await
    }

    pub async fn schedules_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ScheduleRef>, AppError> {
        self.provider.by_ids("/schedules/by-ids", ids).await
    }

    pub async fn lessons(
        &self,
        scope: LessonScope,
        day: &str,
    ) -> Result<Vec<TimetableLesson>, AppError> {
        let (scope, id) = match scope {
            LessonScope::Classroom(id) => ("classroomId", id),
            LessonScope::Employee(id) => ("employeeId", id),
        };
        let params = [
            ("day", Some(day.trim().to_owned())),
            (scope, Some(id.to_string())),
        ];
        self.provider
            .get_nested(&with_query("/schedules/lessons", &params))
            .await
    }

    pub async fn achievements(
        &self,
        semester_id: Uuid,
        enrollment_ids: &[Uuid],
    ) -> Result<Vec<StudentAchievement>, AppError> {
        fetch_in_batches(enrollment_ids, MAX_BATCH_IDS, |enrollment_ids| {
            let body = Achievements {
                semester_id,
                enrollment_ids,
            };
            self.provider.post("/achievements/by-enrollments", body)
        })
        .await
    }

    pub async fn subject_layout(
        &self,
        grade_id: Uuid,
    ) -> Result<Vec<SubjectPlacementRef>, AppError> {
        self.provider
            .get(&format!("/subject-layouts/by-grade/{grade_id}"))
            .await
    }

    pub async fn extracurricular_rosters(
        &self,
        semester_id: Uuid,
    ) -> Result<Vec<ExtracurricularRoster>, AppError> {
        let path = format!("/extracurriculars/rosters?semesterId={semester_id}");
        self.provider.get(&path).await
    }
}
