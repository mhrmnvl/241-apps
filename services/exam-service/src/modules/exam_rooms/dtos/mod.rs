pub mod attendance_files;
pub mod events;
pub mod monitor;
pub mod overview;
pub mod print_and_reset;
pub mod recovery;
pub mod reports;
pub mod seat_plan;
pub mod seats;

use serde::{Deserialize, Deserializer};

pub use attendance_files::{AttendanceFileDto, AttendanceListQuery, AttendanceUploadForm};
pub use events::{
    CreateExamEventRequest, CreateExamRoomRequest, ExamEventDto, ExamEventQuery, ExamRoomDto,
    UpdateExamEventRequest, UpdateExamRoomRequest,
};
pub use monitor::{
    RoomMonitorAbsenceDto, RoomMonitorLastEventDto, RoomMonitorMetaDto, RoomMonitorParticipantDto,
    RoomMonitorQuery, RoomMonitorResponseDto, RoomMonitorRoomDto, RoomMonitorSessionDto,
    RoomMonitorSummaryDto, RoomMonitorTokenDto, RoomMonitorWindowDto,
};
pub use overview::{
    RoomFieldNoteDto, RoomOverviewDto, RoomOverviewQuery, RoomReportListQuery, RoomReportSummaryDto,
};
pub use print_and_reset::{
    IssueSemesterNumbersRequest, IssueSemesterNumbersResponseDto, LookupParticipantNumbersRequest,
    LookupParticipantNumbersResponseDto, ParticipantNumberItemDto, PrintPackDto, PrintPackEventDto,
    PrintPackQuery, PrintPackRoomDto, PrintPackStudentDto, PrintPackSupervisorDto,
    PrintPackTechnicianDto, ResetCredentialsDto, ResetCredentialsItemDto, ResetCredentialsRequest,
};
pub use recovery::{
    AssignSupervisorRequest, AuditLogDto, ExtendRoomTimeRequest, RecoveryReasonRequest,
    RecoverySessionDto, SeatFlagDto, SubstituteSupervisorRequest, SupervisorSlotDto,
};
pub use reports::{
    RecordRoomAbsenceRequest, RecordRoomFieldNoteRequest, ReportAbsenceDto, ReportAuditDto,
    ReportFieldNoteDto, ReportFileUploadForm, ReportScheduleDto, RoomReportDto, RoomReportSlotDto,
    UpdateRoomReportRequest,
};
pub use seat_plan::{
    GenerateSeatRulesInput, GenerateSeatStudentInput, GenerateSeatsMode, GenerateSeatsRequest,
    GenerateSeatsResponseDto, GenerateSeatsRoomDto, SeatLayoutDto, SeatPlanSeatDto,
    SeatPlanStudentDto,
};
pub use seats::{
    AssignSeatsRequest, ExamRoomSeatInput, ExamRoomSeatResponseDto, GenerateRoomSlotsResponseDto,
    RoomAccessCodeDto,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum NullablePatch<T> {
    #[default]
    Keep,
    Set(Option<T>),
}

impl<T> NullablePatch<T> {
    pub fn into_option(self) -> Option<Option<T>> {
        match self {
            Self::Keep => None,
            Self::Set(val) => Some(val),
        }
    }
}

pub(crate) fn deserialize_nullable_patch<'de, D, T>(
    deserializer: D,
) -> Result<NullablePatch<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(NullablePatch::Set)
}
