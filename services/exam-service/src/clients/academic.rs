use std::collections::HashSet;

use async_trait::async_trait;
use platform_core::error::AppError;
pub use service_clients::academic::{
    AcademicClient as HttpAcademicLookup, ClassroomDetail, GradeSummary, SemesterContext,
    SubjectSummary,
};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeachingPair {
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub subject_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeachingAssignmentRef {
    pub subject_id: Uuid,
    pub classroom_id: Uuid,
}

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn active_semester(&self) -> Result<Option<SemesterContext>, AppError>;
    async fn teaching_assignments_of(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentRef>, AppError>;
    async fn teaching_pairs_of(&self, employee_id: Uuid) -> Result<Vec<TeachingPair>, AppError>;
    async fn classrooms_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ClassroomDetail>, AppError>;
    async fn classrooms_of_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<ClassroomDetail>, AppError>;
    async fn grades_by_ids(&self, ids: &[Uuid]) -> Result<Vec<GradeSummary>, AppError>;
    async fn subjects_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SubjectSummary>, AppError>;
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn active_semester(&self) -> Result<Option<SemesterContext>, AppError> {
        Self::active_semester(self).await
    }

    async fn teaching_assignments_of(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentRef>, AppError> {
        let rows = self
            .teaching_assignments_of_employee(employee_id, semester_id)
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| TeachingAssignmentRef {
                subject_id: row.subject_id,
                classroom_id: row.classroom_id,
            })
            .collect())
    }

    async fn teaching_pairs_of(&self, employee_id: Uuid) -> Result<Vec<TeachingPair>, AppError> {
        let Some(semester) = Self::active_semester(self).await? else {
            return Ok(Vec::new());
        };
        let rows = self
            .teaching_assignments_of_employee(employee_id, semester.id)
            .await?;
        let mut seen = HashSet::new();
        Ok(rows
            .into_iter()
            .filter(|row| seen.insert((row.subject_id, row.classroom_grade_id)))
            .map(|row| TeachingPair {
                subject_id: row.subject_id,
                grade_id: row.classroom_grade_id,
                subject_name: row.subject_name,
            })
            .collect())
    }

    async fn classrooms_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ClassroomDetail>, AppError> {
        Self::classrooms_by_ids(self, ids).await
    }

    async fn classrooms_of_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<ClassroomDetail>, AppError> {
        Self::classrooms_of_year(self, academic_year_id).await
    }

    async fn grades_by_ids(&self, ids: &[Uuid]) -> Result<Vec<GradeSummary>, AppError> {
        Self::grades_by_ids(self, ids).await
    }

    async fn subjects_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SubjectSummary>, AppError> {
        Self::subjects_by_ids(self, ids).await
    }
}
