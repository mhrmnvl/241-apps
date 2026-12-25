use platform_core::error::AppError;
use serde::Deserialize;
use uuid::Uuid;

use super::{
    AcademicClient, ClassroomContext, ClassroomDetail, ClassroomSummary, GradeLevelRef,
    HomeroomSupervisor, SupervisedClassroom,
};
use crate::provider::with_query;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContextEmployee {
    user_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContextSupervisor {
    employee_id: Uuid,
    #[serde(default)]
    employee: Option<ContextEmployee>,
}

#[derive(Deserialize)]
struct HomeroomContext {
    supervisor: Option<ContextSupervisor>,
}

#[derive(Deserialize)]
struct Supervises {
    supervises: bool,
}

impl AcademicClient {
    pub async fn classrooms(
        &self,
        academic_year_id: Option<Uuid>,
        grade_id: Option<Uuid>,
    ) -> Result<Vec<ClassroomDetail>, AppError> {
        let path = with_query(
            "/classrooms/list",
            &[
                ("academicYearId", academic_year_id.map(|id| id.to_string())),
                ("gradeId", grade_id.map(|id| id.to_string())),
            ],
        );
        self.provider.get(&path).await
    }

    pub async fn classrooms_of_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<ClassroomDetail>, AppError> {
        let path = format!("/classrooms/by-academic-year/{academic_year_id}");
        self.provider.get(&path).await
    }

    pub async fn classrooms_of_year_cached(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<ClassroomDetail>, AppError> {
        self.year_classrooms
            .get_or_fetch(academic_year_id, self.classrooms_of_year(academic_year_id))
            .await
    }

    pub async fn classrooms_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ClassroomDetail>, AppError> {
        self.provider.by_ids("/classrooms/by-ids", ids).await
    }

    pub async fn classroom(&self, id: Uuid) -> Result<Option<ClassroomDetail>, AppError> {
        self.provider.get(&format!("/classrooms/{id}/detail")).await
    }

    pub async fn classroom_summary(&self, id: Uuid) -> Result<Option<ClassroomSummary>, AppError> {
        self.provider
            .get(&format!("/classrooms/{id}/summary"))
            .await
    }

    pub async fn grade_levels_of_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<GradeLevelRef>, AppError> {
        let path = format!("/classrooms/grade-levels?academicYearId={academic_year_id}");
        self.provider.get(&path).await
    }

    pub async fn classroom_context(
        &self,
        classroom_id: Uuid,
        semester_id: Option<Uuid>,
        subject_limit: Option<u32>,
    ) -> Result<Option<ClassroomContext>, AppError> {
        let path = with_query(
            &format!("/classrooms/{classroom_id}/context"),
            &[
                ("semesterId", semester_id.map(|id| id.to_string())),
                ("subjectLimit", subject_limit.map(|limit| limit.to_string())),
            ],
        );
        self.provider.get_nested(&path).await
    }

    pub async fn homeroom_supervisor(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<HomeroomSupervisor>, AppError> {
        let path = format!("/classrooms/{classroom_id}/context?semesterId={semester_id}");
        let context: Option<HomeroomContext> = self.provider.get_nested(&path).await?;
        let Some(supervisor) = context.and_then(|context| context.supervisor) else {
            return Ok(None);
        };
        let Some(employee) = supervisor.employee else {
            return Err(AppError::service_unavailable("HOMEROOM_DATA_INCOMPLETE"));
        };
        Ok(Some(HomeroomSupervisor {
            employee_id: supervisor.employee_id,
            user_id: employee.user_id,
        }))
    }

    pub async fn supervises_classroom(
        &self,
        employee_id: Uuid,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<bool, AppError> {
        let path = format!(
            "/classrooms/supervises?employeeId={employee_id}&classroomId={classroom_id}&semesterId={semester_id}"
        );
        let answer: Supervises = self.provider.get(&path).await?;
        Ok(answer.supervises)
    }

    pub async fn supervised_classrooms(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<SupervisedClassroom>, AppError> {
        let path =
            format!("/classrooms/supervised?employeeId={employee_id}&semesterId={semester_id}");
        self.provider.get(&path).await
    }
}
