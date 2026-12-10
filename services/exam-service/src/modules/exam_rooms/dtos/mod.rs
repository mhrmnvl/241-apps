pub mod events;
pub mod print_and_reset;
pub mod recovery;
pub mod seat_plan;
pub mod seats;

use serde::{Deserialize, Deserializer};

pub use events::{
    CreateExamEventRequest, CreateExamRoomRequest, ExamEventDto, ExamEventQuery, ExamRoomDto,
    UpdateExamEventRequest, UpdateExamRoomRequest,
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
