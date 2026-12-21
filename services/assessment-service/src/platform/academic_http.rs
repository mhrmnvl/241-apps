use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use super::academic_http_extra as extra;
use super::academic_lookup::AcademicLookupPort;
use super::academic_types::{
    AcademicSettingSummary, ActiveSemester, ClassroomSummary, ExtracurricularRoster,
    HomeroomSupervisor, LessonScope, PassingScoreQuery, ResolvedPassingScore, ScheduleRef,
    SemesterSummary, StudentAchievement, SubjectNameRef, SubjectPlacementRef, SupervisedClassroom,
    TeachingAssignmentDetail, TeachingLoad, TimetableLesson,
};
use super::http_helpers::post_ids_chunked;

const SUBJECT_BATCH_LIMIT: usize = 200;
const STANDARD_BATCH_LIMIT: usize = 500;

pub struct HttpAcademicLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpAcademicLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, AppError> {
        self.client.get_data(&self.base_url, path).await
    }

    async fn post_ids<T: DeserializeOwned>(
        &self,
        path: &str,
        ids: &[Uuid],
        limit: usize,
    ) -> Result<Vec<T>, AppError> {
        post_ids_chunked(&self.client, &self.base_url, path, ids, limit).await
    }
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn find_setting(&self) -> Result<Option<AcademicSettingSummary>, AppError> {
        self.get("/academic-settings/summary").await
    }

    async fn find_passing_scores(
        &self,
        queries: &[PassingScoreQuery],
    ) -> Result<Vec<ResolvedPassingScore>, AppError> {
        extra::find_passing_scores(&self.client, &self.base_url, queries).await
    }

    async fn teaching_assignment_exists(&self, id: Uuid) -> Result<bool, AppError> {
        let path = format!("/teaching-assignments/{id}/exists");
        extra::fetch_exists(&self.client, &self.base_url, &path).await
    }

    async fn teaching_assignment_belongs_to(
        &self,
        id: Uuid,
        employee_id: Uuid,
    ) -> Result<bool, AppError> {
        let path = format!("/teaching-assignments/{id}/exists?employeeId={employee_id}");
        extra::fetch_exists(&self.client, &self.base_url, &path).await
    }

    async fn list_teaching_assignments(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError> {
        self.post_ids("/teaching-assignments/by-ids", ids, STANDARD_BATCH_LIMIT)
            .await
    }

    async fn list_extracurricular_rosters(
        &self,
        semester_id: Uuid,
    ) -> Result<Vec<ExtracurricularRoster>, AppError> {
        let path = format!("/extracurriculars/rosters?semesterId={semester_id}");
        self.get(&path).await
    }

    async fn find_teaching_assignment_id(
        &self,
        classroom_id: Uuid,
        subject_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<Uuid>, AppError> {
        let path = format!(
            "/teaching-assignments/find?classroomId={classroom_id}&subjectId={subject_id}&semesterId={semester_id}"
        );
        extra::fetch_optional_id(&self.client, &self.base_url, &path).await
    }

    async fn list_teaching_assignments_by_employee(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError> {
        let path = format!(
            "/teaching-assignments/by-employee?employeeId={employee_id}&semesterId={semester_id}"
        );
        self.get(&path).await
    }

    async fn list_teaching_assignments_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError> {
        let path = format!(
            "/teaching-assignments/by-classroom?classroomId={classroom_id}&semesterId={semester_id}"
        );
        self.get(&path).await
    }

    async fn list_schedules(&self, ids: &[Uuid]) -> Result<Vec<ScheduleRef>, AppError> {
        self.post_ids("/schedules/by-ids", ids, STANDARD_BATCH_LIMIT)
            .await
    }

    async fn summarize_teaching_load(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<TeachingLoad, AppError> {
        let path =
            format!("/teaching-assignments/load?employeeId={employee_id}&semesterId={semester_id}");
        self.get(&path).await
    }

    async fn supervises_classroom(
        &self,
        employee_id: Uuid,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<bool, AppError> {
        let path = format!(
            "/classrooms/supervises?employeeId={employee_id}&classroomId={classroom_id}&semesterId={semester_id}"
        );
        extra::fetch_supervises(&self.client, &self.base_url, &path).await
    }

    async fn find_homeroom_supervisor(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<HomeroomSupervisor>, AppError> {
        extra::find_homeroom_supervisor(&self.client, &self.base_url, classroom_id, semester_id)
            .await
    }

    async fn list_supervised_classrooms(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<SupervisedClassroom>, AppError> {
        let path =
            format!("/classrooms/supervised?employeeId={employee_id}&semesterId={semester_id}");
        self.get(&path).await
    }

    async fn list_semester_classrooms(
        &self,
        semester_id: Uuid,
    ) -> Result<Vec<SupervisedClassroom>, AppError> {
        extra::list_semester_classrooms(&self.client, &self.base_url, semester_id).await
    }

    async fn list_lessons(
        &self,
        scope: LessonScope,
        day: &str,
    ) -> Result<Vec<TimetableLesson>, AppError> {
        extra::list_lessons(&self.client, &self.base_url, scope, day).await
    }

    async fn find_active_academic_year_id(&self) -> Result<Option<Uuid>, AppError> {
        extra::fetch_optional_id(&self.client, &self.base_url, "/academic-years/active").await
    }

    async fn find_active_semester(&self) -> Result<Option<ActiveSemester>, AppError> {
        self.get("/semesters/active").await
    }

    async fn list_achievements(
        &self,
        semester_id: Uuid,
        enrollment_ids: &[Uuid],
    ) -> Result<Vec<StudentAchievement>, AppError> {
        extra::list_achievements(&self.client, &self.base_url, semester_id, enrollment_ids).await
    }

    async fn list_subject_layout(
        &self,
        grade_id: Uuid,
    ) -> Result<Vec<SubjectPlacementRef>, AppError> {
        let path = format!("/subject-layouts/by-grade/{grade_id}");
        self.get(&path).await
    }

    async fn list_subjects(&self, ids: &[Uuid]) -> Result<Vec<SubjectNameRef>, AppError> {
        self.post_ids("/subjects/by-ids", ids, SUBJECT_BATCH_LIMIT)
            .await
    }

    async fn list_classrooms(&self, ids: &[Uuid]) -> Result<Vec<ClassroomSummary>, AppError> {
        self.post_ids("/classrooms/by-ids", ids, STANDARD_BATCH_LIMIT)
            .await
    }

    async fn list_semesters(&self, ids: &[Uuid]) -> Result<Vec<SemesterSummary>, AppError> {
        self.post_ids("/semesters/by-ids", ids, STANDARD_BATCH_LIMIT)
            .await
    }

    async fn find_semester(&self, id: Uuid) -> Result<Option<SemesterSummary>, AppError> {
        self.get(&format!("/semesters/{id}/summary")).await
    }

    async fn find_classroom(&self, id: Uuid) -> Result<Option<ClassroomSummary>, AppError> {
        self.get(&format!("/classrooms/{id}/summary")).await
    }
}
