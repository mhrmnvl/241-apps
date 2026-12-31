use async_trait::async_trait;
use service_kit::error::AppError;
use uuid::Uuid;

pub use service_clients::academic::{
    AcademicClient as HttpAcademicLookup, AcademicSettingSummary, ClassroomDetail,
    ExtracurricularRoster, HomeroomSupervisor, LessonScope, PassingScoreQuery,
    ResolvedPassingScore, ScheduleRef, SemesterContext, SemesterTypeCode, StudentAchievement,
    SubjectPlacementRef, SupervisedClassroom, TeachingAssignmentDetail, TeachingLoad,
    TimetableLesson, UnscheduledAssignment,
};

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn find_setting(&self) -> Result<Option<AcademicSettingSummary>, AppError>;
    async fn find_passing_scores(
        &self,
        queries: &[PassingScoreQuery],
    ) -> Result<Vec<ResolvedPassingScore>, AppError>;
    async fn semesters_for_cleanup(&self) -> Result<Vec<SemesterContext>, AppError>;
    async fn unscheduled_assignments(
        &self,
        semester_id: Uuid,
    ) -> Result<Vec<UnscheduledAssignment>, AppError>;
    async fn remove_empty_assignment(
        &self,
        id: Uuid,
        classroom_id: Uuid,
        semester_id: Uuid,
        version: &str,
        has_other_assignment: bool,
    ) -> Result<bool, AppError>;
    async fn teaching_assignment_exists(&self, id: Uuid) -> Result<bool, AppError>;
    async fn teaching_assignment_belongs_to(
        &self,
        id: Uuid,
        employee_id: Uuid,
    ) -> Result<bool, AppError>;
    async fn list_teaching_assignments(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError>;
    async fn list_extracurricular_rosters(
        &self,
        semester_id: Uuid,
    ) -> Result<Vec<ExtracurricularRoster>, AppError>;
    async fn find_teaching_assignment_id(
        &self,
        classroom_id: Uuid,
        subject_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<Uuid>, AppError>;
    async fn list_teaching_assignments_by_employee(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError>;
    async fn list_teaching_assignments_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentDetail>, AppError>;
    async fn list_schedules(&self, ids: &[Uuid]) -> Result<Vec<ScheduleRef>, AppError>;
    async fn summarize_teaching_load(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<TeachingLoad, AppError>;
    async fn supervises_classroom(
        &self,
        employee_id: Uuid,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<bool, AppError>;
    async fn find_homeroom_supervisor(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Option<HomeroomSupervisor>, AppError>;
    async fn list_supervised_classrooms(
        &self,
        employee_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<SupervisedClassroom>, AppError>;
    async fn list_semester_classrooms(
        &self,
        semester_id: Uuid,
    ) -> Result<Vec<SupervisedClassroom>, AppError>;
    async fn list_lessons(
        &self,
        scope: LessonScope,
        day: &str,
    ) -> Result<Vec<TimetableLesson>, AppError>;
    async fn find_active_academic_year_id(&self) -> Result<Option<Uuid>, AppError>;
    async fn find_active_semester(&self) -> Result<Option<SemesterContext>, AppError>;
    async fn list_achievements(
        &self,
        semester_id: Uuid,
        enrollment_ids: &[Uuid],
    ) -> Result<Vec<StudentAchievement>, AppError>;
    async fn list_subject_places(&self, ids: &[Uuid])
    -> Result<Vec<SubjectPlacementRef>, AppError>;
    async fn list_classrooms(&self, ids: &[Uuid]) -> Result<Vec<ClassroomDetail>, AppError>;
    async fn list_semesters(&self, ids: &[Uuid]) -> Result<Vec<SemesterContext>, AppError>;
    async fn find_semester(&self, id: Uuid) -> Result<Option<SemesterContext>, AppError>;
    async fn find_classroom(&self, id: Uuid) -> Result<Option<ClassroomDetail>, AppError>;
}
