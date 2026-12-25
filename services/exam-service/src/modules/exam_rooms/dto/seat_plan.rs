use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::ExamRoom;
use crate::modules::exam_rooms::seat_generate::{PlanStudent, PlannedSeat, SeatOrder, SeatPlan};
use crate::modules::exam_rooms::seat_layout::{SeatLayout, SeatSide};
use platform_core::gender::UserGender;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GenerateSeatStudentInput {
    pub student_id: Uuid,
    pub classroom_id: Uuid,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GenerateSeatRulesInput {
    #[serde(default)]
    pub order: Option<SeatOrder>,
    #[serde(default)]
    pub separate_gender: Option<bool>,
    #[serde(default)]
    pub spread_grades: Option<bool>,
    #[serde(default)]
    pub spread_classrooms: Option<bool>,
    #[serde(default)]
    #[schema(minimum = 1, maximum = 10)]
    pub lanes_per_side: Option<i32>,
    #[serde(default)]
    #[schema(min_length = 1, max_length = 100)]
    pub seed: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum GenerateSeatsMode {
    Preview,
    Apply,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GenerateSeatsRequest {
    pub mode: GenerateSeatsMode,
    #[serde(default)]
    pub replace_existing: Option<bool>,
    #[schema(max_items = 1000)]
    pub students: Vec<GenerateSeatStudentInput>,
    #[serde(default)]
    pub room_ids: Option<Vec<Uuid>>,
    #[serde(default)]
    pub rules: Option<GenerateSeatRulesInput>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SeatPlanStudentDto {
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub grade_level: i32,
    pub gender: Option<UserGender>,
    pub name: String,
}

impl From<PlanStudent> for SeatPlanStudentDto {
    fn from(s: PlanStudent) -> Self {
        Self {
            student_id: s.student_id,
            classroom_id: s.classroom_id,
            grade_level: s.grade_level,
            gender: s.gender,
            name: s.name,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SeatPlanSeatDto {
    pub room_id: Uuid,
    pub desk: usize,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub grade_level: i32,
    pub gender: Option<UserGender>,
    pub side: SeatSide,
    pub row: usize,
    pub lane: usize,
}

impl From<PlannedSeat> for SeatPlanSeatDto {
    fn from(s: PlannedSeat) -> Self {
        Self {
            room_id: s.room_id,
            desk: s.desk,
            student_id: s.student_id,
            classroom_id: s.classroom_id,
            grade_level: s.grade_level,
            gender: s.gender,
            side: s.side,
            row: s.row,
            lane: s.lane,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SeatLayoutDto {
    pub lanes: usize,
    pub rows: usize,
    pub left: usize,
    pub right: usize,
}

impl From<SeatLayout> for SeatLayoutDto {
    fn from(l: SeatLayout) -> Self {
        Self {
            lanes: l.lanes,
            rows: l.rows,
            left: l.left,
            right: l.right,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GenerateSeatsRoomDto {
    pub room_id: Uuid,
    pub code: String,
    pub capacity: i32,
    pub layout: SeatLayoutDto,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GenerateSeatsResponseDto {
    pub applied: bool,
    pub rooms: Vec<GenerateSeatsRoomDto>,
    pub seats: Vec<SeatPlanSeatDto>,
    pub unseated: Vec<SeatPlanStudentDto>,
    pub unknown_gender: Vec<SeatPlanStudentDto>,
    pub adjacent_same_grade: usize,
    pub adjacent_same_classroom: usize,
}

impl GenerateSeatsResponseDto {
    pub fn from_plan(
        applied: bool,
        picked: Vec<ExamRoom>,
        layouts: Vec<SeatLayout>,
        plan: SeatPlan,
    ) -> Self {
        let rooms = picked
            .into_iter()
            .zip(layouts)
            .map(|(room, layout)| GenerateSeatsRoomDto {
                room_id: room.id,
                code: room.code,
                capacity: room.capacity,
                layout: SeatLayoutDto::from(layout),
            })
            .collect();
        Self {
            applied,
            rooms,
            seats: plan.seats.into_iter().map(SeatPlanSeatDto::from).collect(),
            unseated: plan
                .unseated
                .into_iter()
                .map(SeatPlanStudentDto::from)
                .collect(),
            unknown_gender: plan
                .unknown_gender
                .into_iter()
                .map(SeatPlanStudentDto::from)
                .collect(),
            adjacent_same_grade: plan.adjacent_same_grade,
            adjacent_same_classroom: plan.adjacent_same_classroom,
        }
    }
}
