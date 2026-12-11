use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::ExamRoomSeat;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExamRoomSeatInput {
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    #[serde(default)]
    #[schema(minimum = 1)]
    pub seat_number: Option<i32>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamRoomSeatResponseDto {
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    #[schema(minimum = 1)]
    pub seat_number: i32,
}

impl From<ExamRoomSeat> for ExamRoomSeatResponseDto {
    fn from(seat: ExamRoomSeat) -> Self {
        Self {
            student_id: seat.student_id,
            classroom_id: seat.classroom_id,
            seat_number: seat.seat_number,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssignSeatsRequest {
    #[schema(max_items = 500)]
    pub students: Vec<ExamRoomSeatInput>,
    #[serde(default)]
    pub room_ids: Option<Vec<Uuid>>,
    #[serde(default)]
    pub interleave_by_classroom: Option<bool>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomAccessCodeDto {
    pub access_code: String,
    pub rotation: i32,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GenerateRoomSlotsResponseDto {
    pub created: usize,
    pub skipped: usize,
}
