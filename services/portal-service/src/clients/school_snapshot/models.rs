use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub use service_clients::academic::{
    SchoolAcademicAchievementSnapshot, SchoolAcademicCalendarEntrySnapshot, SchoolAcademicDay,
    SchoolAcademicDaySnapshot, SchoolAcademicExtracurricularSnapshot, SchoolAcademicGradeSnapshot,
    SchoolAcademicScheduleSnapshot, SchoolAcademicSlotSnapshot, SchoolAcademicSnapshot,
    SchoolAcademicSubjectGroupSnapshot, SchoolAcademicSubjectSnapshot,
    SchoolAcademicTimetableSnapshot, SchoolAcademicYearSnapshot,
};
pub use service_clients::identity::{
    SchoolAddressPartsSnapshot, SchoolIdentitySnapshot, SchoolSocialMediaSnapshot,
};
pub use service_clients::student::SchoolStudentSnapshot;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolLeadershipMemberDto {
    pub user_id: Uuid,
    pub name: Option<String>,
    pub position_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolEmployeeSnapshot {
    pub total_employees: i64,
    pub teacher_count: i64,
    pub staff_count: i64,
    pub leadership: Vec<SchoolLeadershipMemberDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[schema(as = SchoolLiveSnapshotDto)]
pub struct SchoolSnapshot {
    pub identity: Option<SchoolIdentitySnapshot>,
    pub academic: Option<SchoolAcademicSnapshot>,
    pub employee: Option<SchoolEmployeeSnapshot>,
    pub student: Option<SchoolStudentSnapshot>,
    pub synced_at: Timestamp,
}

pub type SchoolLiveSnapshotDto = SchoolSnapshot;
