use async_trait::async_trait;
use service_clients::academic::AcademicClient;
use service_kit::error::AppError;
use uuid::Uuid;

use super::academic_lookup::{
    AcademicLookupPort, AcademicSettingSummary, ClassroomDetail, ExtracurricularRoster,
    HomeroomSupervisor, LessonScope, PassingScoreQuery, ResolvedPassingScore, ScheduleRef,
    SemesterContext, StudentAchievement, SubjectPlacementRef, SupervisedClassroom,
    TeachingAssignmentDetail, TeachingLoad, TimetableLesson, UnscheduledAssignment,
};

#[async_trait]
impl AcademicLookupPort for AcademicClient {
    async fn find_setting(&self) -> Result<Option<AcademicSettingSummary>, AppError> {
        self.settings().await
    }

    async fn find_passing_scores(
        &self,
        queries: &[PassingScoreQuery],
    ) -> Result<Vec<ResolvedPassingScore>, AppError> {
        self.passing_scores(queries).await
    }

    async fn semesters_for_cleanup(&self) -> Result<Vec<SemesterContext>, AppError> {
        self.semesters().await
    }

    async fn unscheduled_assignments(
        &self,
        semester_id: Uuid,
    ) -> Result<Vec<UnscheduledAssignment>, AppError> {
        Self::unscheduled_assignments(self, semester_id).await
    }

    async fn remove_empty_assignment(
        &self,
        id: Uuid,
        classroom_id: Uuid,
        semester_id: Uuid,
        version: &str,
        has_other_assignment: bool,
    ) -> Result<bool, AppError> {
        Self::remove_empty_assignment(
            self,
            id,
            classroom_id,
            semester_id,
            version,
            has_other_assignment,
        )
        .await
    }

    async fn teaching_assignment_exists(&self, id: Uuid) -> Result<bool, AppError> {
        Self::teaching_assignment_exists(self, id, None).await
    }

    async fn teaching_assignment_belongs_to(
        &self,
        id: Uuid,
        employee_id: Uuid,
    ) -> Result<bool, AppError> {
        Self::teaching_assignment_exists(self, id, Some(employee_id)).await
    }

    async fn list_teaching_assignments(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError> {
        self.teaching_assignments_by_ids(ids).await
    }

    async fn list_extracurricular_rosters(
        &self,
        semester_id: Uuid,
    ) -> Result<Vec<ExtracurricularRoster>, AppError> {
        self.extracurricular_rosters(semester_id).await
    }

    async fn find_teaching_assignment_id(
        &self,
        classroom_id: Uuid,
        subject_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<Uuid>, AppError> {
        self.find_teaching_assignment(classroom_id, subject_id, semester_id)
            .await
    }

    async fn list_teaching_assignments_by_employee(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError> {
        self.teaching_assignments_of_employee(employee_id, semester_id)
            .await
    }

    async fn list_teaching_assignments_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError> {
        self.teaching_assignments_of_classroom(classroom_id, semester_id)
            .await
    }

    async fn list_schedules(&self, ids: &[Uuid]) -> Result<Vec<ScheduleRef>, AppError> {
        self.schedules_by_ids(ids).await
    }

    async fn summarize_teaching_load(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<TeachingLoad, AppError> {
        self.teaching_load(employee_id, semester_id).await
    }

    async fn supervises_classroom(
        &self,
        employee_id: Uuid,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<bool, AppError> {
        Self::supervises_classroom(self, employee_id, classroom_id, semester_id).await
    }

    async fn find_homeroom_supervisor(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<HomeroomSupervisor>, AppError> {
        self.homeroom_supervisor(classroom_id, semester_id).await
    }

    async fn list_supervised_classrooms(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<SupervisedClassroom>, AppError> {
        self.supervised_classrooms(employee_id, semester_id).await
    }

    async fn list_semester_classrooms(
        &self,
        semester_id: Uuid,
    ) -> Result<Vec<SupervisedClassroom>, AppError> {
        let Some(semester) = self.semester(semester_id).await? else {
            return Ok(Vec::new());
        };
        let classrooms = self.classrooms_of_year(semester.academic_year_id).await?;
        Ok(classrooms
            .into_iter()
            .map(SupervisedClassroom::from)
            .collect())
    }

    async fn list_lessons(
        &self,
        scope: LessonScope,
        day: &str,
    ) -> Result<Vec<TimetableLesson>, AppError> {
        self.lessons(scope, day).await
    }

    async fn find_active_academic_year_id(&self) -> Result<Option<Uuid>, AppError> {
        Ok(self.active_academic_year().await?.map(|year| year.id))
    }

    async fn find_active_semester(&self) -> Result<Option<SemesterContext>, AppError> {
        self.active_semester().await
    }

    async fn list_achievements(
        &self,
        semester_id: Uuid,
        enrollment_ids: &[Uuid],
    ) -> Result<Vec<StudentAchievement>, AppError> {
        self.achievements(semester_id, enrollment_ids).await
    }

    async fn list_subject_places(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<SubjectPlacementRef>, AppError> {
        self.subject_places(ids).await
    }

    async fn list_classrooms(&self, ids: &[Uuid]) -> Result<Vec<ClassroomDetail>, AppError> {
        self.classrooms_by_ids(ids).await
    }

    async fn list_semesters(&self, ids: &[Uuid]) -> Result<Vec<SemesterContext>, AppError> {
        self.semesters_by_ids(ids).await
    }

    async fn find_semester(&self, id: Uuid) -> Result<Option<SemesterContext>, AppError> {
        self.semester(id).await
    }

    async fn find_classroom(&self, id: Uuid) -> Result<Option<ClassroomDetail>, AppError> {
        self.classroom(id).await
    }
}
