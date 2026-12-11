use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ExamError;
use crate::shared::shuffle::seeded_shuffle;

use super::seat_layout::{SeatLayout, SeatSide, position_of};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SeatGender {
    Male,
    Female,
}

impl SeatGender {
    pub fn from_profile(raw: Option<&str>) -> Option<Self> {
        match raw {
            Some("MALE") => Some(Self::Male),
            Some("FEMALE") => Some(Self::Female),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum SeatOrder {
    Alphabetical,
    Random,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStudent {
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub grade_level: i32,
    pub gender: Option<SeatGender>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRoom {
    pub room_id: Uuid,
    pub code: String,
    pub capacity: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatRules {
    pub order: SeatOrder,
    pub separate_gender: bool,
    pub spread_grades: bool,
    pub spread_classrooms: bool,
    pub lanes_per_side: usize,
    pub seed: String,
}

impl SeatRules {
    pub fn defaults_with_seed(seed: String) -> Self {
        Self {
            order: SeatOrder::Alphabetical,
            separate_gender: true,
            spread_grades: true,
            spread_classrooms: true,
            lanes_per_side: 4,
            seed,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedSeat {
    pub room_id: Uuid,
    pub desk: usize,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub grade_level: i32,
    pub gender: Option<SeatGender>,
    pub side: SeatSide,
    pub row: usize,
    pub lane: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatPlan {
    pub seats: Vec<PlannedSeat>,
    pub unseated: Vec<PlanStudent>,
    pub unknown_gender: Vec<PlanStudent>,
    pub adjacent_same_grade: usize,
    pub adjacent_same_classroom: usize,
}

pub fn assert_can_replace_seats(
    existing_count: i64,
    replace_existing: bool,
) -> Result<(), ExamError> {
    if existing_count > 0 && !replace_existing {
        return Err(ExamError::conflict(
            "SEATS_EXIST",
            "Kursi periode ini sudah ada. Konfirmasi untuk menimpa.",
        ));
    }
    Ok(())
}

pub(crate) fn by_name(a: &PlanStudent, b: &PlanStudent) -> Ordering {
    a.name
        .to_lowercase()
        .cmp(&b.name.to_lowercase())
        .then_with(|| a.name.cmp(&b.name))
        .then_with(|| a.student_id.to_string().cmp(&b.student_id.to_string()))
}

pub(crate) fn seat_of(
    room: &PlanRoom,
    desk: usize,
    student: &PlanStudent,
    layout: SeatLayout,
) -> Option<PlannedSeat> {
    let pos = position_of(desk, layout)?;
    Some(PlannedSeat {
        room_id: room.room_id,
        desk,
        student_id: student.student_id,
        classroom_id: student.classroom_id,
        grade_level: student.grade_level,
        gender: student.gender,
        side: pos.side,
        row: pos.row,
        lane: pos.lane,
    })
}

pub(crate) fn sorted_by_name(students: &[PlanStudent]) -> Vec<PlanStudent> {
    let mut list = students.to_vec();
    list.sort_by(by_name);
    list
}

pub(crate) fn classroom_queues(
    students: &[PlanStudent],
    rules: &SeatRules,
) -> Vec<Vec<PlanStudent>> {
    let mut sorted = students.to_vec();
    sorted.sort_by_key(|a| a.student_id.to_string());
    let mut by_class: BTreeMap<String, Vec<PlanStudent>> = BTreeMap::new();
    for student in sorted {
        by_class
            .entry(student.classroom_id.to_string())
            .or_default()
            .push(student);
    }
    by_class
        .into_values()
        .map(|mut list| {
            if rules.order == SeatOrder::Random {
                seeded_shuffle(&list, &rules.seed)
            } else {
                list.sort_by(by_name);
                list
            }
        })
        .collect()
}
