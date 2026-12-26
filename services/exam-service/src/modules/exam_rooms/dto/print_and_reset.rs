use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use service_kit::error::Refusal;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct PrintPackQuery {
    #[param(rename = "roomId")]
    pub room_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintPackStudentDto {
    pub seat_number: i32,
    pub student_id: Uuid,
    pub name: Option<String>,
    pub nis: Option<String>,
    pub classroom_name: Option<String>,
    pub participant_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintPackTechnicianDto {
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintPackSupervisorDto {
    pub slot_id: Uuid,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintPackRoomDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub building: Option<String>,
    pub technician: Option<PrintPackTechnicianDto>,
    pub supervisors: Vec<PrintPackSupervisorDto>,
    pub students: Vec<PrintPackStudentDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintPackEventDto {
    pub id: Uuid,
    pub name: String,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintPackDto {
    pub event: PrintPackEventDto,
    pub rooms: Vec<PrintPackRoomDto>,
    pub warnings: Vec<Refusal>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResetCredentialsRequest {
    pub confirm: bool,
}

#[derive(Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResetCredentialsItemDto {
    pub student_id: Uuid,
    pub username: String,
    pub password: String,
}

#[derive(Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResetCredentialsDto {
    pub items: Vec<ResetCredentialsItemDto>,
    pub skipped: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IssueSemesterNumbersRequest {
    pub semester_id: Uuid,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IssueSemesterNumbersResponseDto {
    pub issued: usize,
    pub skipped: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LookupParticipantNumbersRequest {
    pub semester_id: Uuid,
    #[schema(max_items = 1000)]
    pub student_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParticipantNumberItemDto {
    pub student_id: Uuid,
    pub number: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LookupParticipantNumbersResponseDto {
    pub items: Vec<ParticipantNumberItemDto>,
}
