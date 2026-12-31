pub mod client;
mod fetch;
pub mod models;
mod store;

use async_trait::async_trait;

pub use client::HttpSchoolSnapshot;
pub use models::{
    SchoolAcademicAchievementSnapshot, SchoolAcademicCalendarEntrySnapshot, SchoolAcademicDay,
    SchoolAcademicDaySnapshot, SchoolAcademicExtracurricularSnapshot, SchoolAcademicGradeSnapshot,
    SchoolAcademicScheduleSnapshot, SchoolAcademicSlotSnapshot, SchoolAcademicSnapshot,
    SchoolAcademicSubjectGroupSnapshot, SchoolAcademicSubjectSnapshot,
    SchoolAcademicTimetableSnapshot, SchoolAcademicYearSnapshot, SchoolAddressPartsSnapshot,
    SchoolEmployeeSnapshot, SchoolIdentitySnapshot, SchoolLeadershipMemberDto,
    SchoolLiveSnapshotDto, SchoolSnapshot, SchoolSocialMediaSnapshot, SchoolStudentSnapshot,
};

#[async_trait]
pub trait SchoolSnapshotPort: Send + Sync {
    async fn get_snapshot(&self) -> SchoolSnapshot;
}
