use std::collections::{HashMap, VecDeque};

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use crate::error::ExamError;

use super::NewExamRoomSeat;

pub const MIN_RECOVERY_REASON_LENGTH: usize = 5;
pub const MAX_REASON_LENGTH: usize = 300;
pub const MIN_EXTRA_MINUTES: i32 = 1;
pub const MAX_EXTRA_MINUTES: i32 = 120;
pub const MAX_TOTAL_EXTRA_MINUTES: i32 = 180;
pub const MAX_PAST_END_MINUTES: i64 = 30;

pub fn room_scope(room_id: Uuid) -> String {
    format!("room:{room_id}")
}

pub fn assert_recovery_reason(reason: &str) -> Result<String, ExamError> {
    let trimmed = reason.trim();
    if trimmed.chars().count() < MIN_RECOVERY_REASON_LENGTH {
        return Err(ExamError::bad_request_code(
            "REASON_REQUIRED",
            "Alasan tindakan wajib diisi minimal 5 karakter",
        ));
    }
    if trimmed.chars().count() > MAX_REASON_LENGTH {
        return Err(ExamError::bad_request(format!(
            "Alasan tindakan maksimal {MAX_REASON_LENGTH} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub fn assert_extra_minutes(minutes: i32) -> Result<i32, ExamError> {
    if !(MIN_EXTRA_MINUTES..=MAX_EXTRA_MINUTES).contains(&minutes) {
        return Err(ExamError::bad_request(format!(
            "Tambahan waktu harus {MIN_EXTRA_MINUTES} sampai {MAX_EXTRA_MINUTES} menit"
        )));
    }
    Ok(minutes)
}

pub fn assert_total_extra_minutes(total: i32) -> Result<i32, ExamError> {
    if total > MAX_TOTAL_EXTRA_MINUTES {
        return Err(ExamError::bad_request(format!(
            "Total tambahan waktu tidak boleh melebihi {MAX_TOTAL_EXTRA_MINUTES} menit"
        )));
    }
    Ok(total)
}

pub fn past_end_limit(ends_at: DateTime<Utc>) -> DateTime<Utc> {
    ends_at + TimeDelta::minutes(MAX_PAST_END_MINUTES)
}

pub fn interleave_by_classroom(students: &[NewExamRoomSeat]) -> Vec<NewExamRoomSeat> {
    let mut order: Vec<Uuid> = Vec::new();
    let mut buckets: HashMap<Uuid, VecDeque<NewExamRoomSeat>> = HashMap::new();
    for student in students {
        if !buckets.contains_key(&student.classroom_id) {
            order.push(student.classroom_id);
        }
        buckets
            .entry(student.classroom_id)
            .or_default()
            .push_back(student.clone());
    }
    let mut ordered = Vec::with_capacity(students.len());
    loop {
        let mut moved = false;
        for classroom_id in &order {
            if let Some(next) = buckets.get_mut(classroom_id).and_then(VecDeque::pop_front) {
                ordered.push(next);
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    ordered
}
