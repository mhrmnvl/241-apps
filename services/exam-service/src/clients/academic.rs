use std::collections::HashSet;

use async_trait::async_trait;
pub use service_clients::academic::{
    AcademicClient as HttpAcademicLookup, ClassroomDetail, GradeSummary, SemesterContext,
    SubjectSummary,
};
use service_kit::error::AppError;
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
        Self::classrooms_by_ids(self, ids).await.map(with_names)
    }

    async fn classrooms_of_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<ClassroomDetail>, AppError> {
        Self::classrooms_of_year(self, academic_year_id)
            .await
            .map(with_names)
    }

    async fn grades_by_ids(&self, ids: &[Uuid]) -> Result<Vec<GradeSummary>, AppError> {
        Self::grades_by_ids(self, ids).await
    }

    async fn subjects_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SubjectSummary>, AppError> {
        Self::subjects_by_ids(self, ids).await
    }
}

fn with_names(mut rooms: Vec<ClassroomDetail>) -> Vec<ClassroomDetail> {
    for room in &mut rooms {
        if room.name.is_none() {
            room.name = Some(room.code.clone());
        }
    }
    rooms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_classroom_without_an_alias_is_shown_by_its_code() {
        let room = |name: Option<&str>| ClassroomDetail {
            id: Uuid::nil(),
            code: "VII-A".to_owned(),
            name: name.map(str::to_owned),
            display_name: None,
            grade_id: Uuid::nil(),
            academic_year_id: Uuid::nil(),
            capacity: 30,
            grade_level: None,
            grade_name: None,
        };
        let names: Vec<Option<String>> = with_names(vec![room(None), room(Some("VII Putra"))])
            .into_iter()
            .map(|room| room.name)
            .collect();
        assert_eq!(
            names,
            [Some("VII-A".to_owned()), Some("VII Putra".to_owned())]
        );
    }
}
