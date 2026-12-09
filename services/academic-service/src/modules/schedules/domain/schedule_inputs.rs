use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::day::Day;

pub(crate) const MAX_ROOM_CHARS: usize = 50;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ScheduleListFilter {
    pub teaching_assignment_id: Option<Uuid>,
    pub day: Option<Day>,
    pub time_slot_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LessonsScope {
    Classroom(Uuid),
    Employee(Uuid),
}

impl LessonsScope {
    pub(crate) fn from_xor(
        classroom_id: Option<Uuid>,
        employee_id: Option<Uuid>,
    ) -> Result<Self, AppError> {
        match (classroom_id, employee_id) {
            (Some(cid), None) => Ok(Self::Classroom(cid)),
            (None, Some(eid)) => Ok(Self::Employee(eid)),
            _ => Err(AppError::bad_request(
                "Tepat satu dari classroomId atau employeeId wajib diisi",
            )),
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateScheduleInput {
    pub teaching_assignment_id: Uuid,
    pub time_slot_id: Uuid,
    pub day: Day,
    pub room: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateSchedule {
    pub teaching_assignment_id: Uuid,
    pub time_slot_id: Uuid,
    pub day: Day,
    pub room: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateScheduleInput {
    pub teaching_assignment_id: Option<Uuid>,
    pub time_slot_id: Option<Uuid>,
    pub day: Option<Day>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub room: PatchField<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateSchedule {
    pub teaching_assignment_id: Option<Uuid>,
    pub time_slot_id: Option<Uuid>,
    pub day: Option<Day>,
    pub room: PatchField<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchScheduleLessonInput {
    pub time_slot_id: Uuid,
    pub subject_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchUpsertScheduleInput {
    pub day: Day,
    pub lessons: Vec<BatchScheduleLessonInput>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedBatchUpsertSchedule {
    pub day: Day,
    pub lessons: Vec<BatchScheduleLessonInput>,
}

fn validate_optional_room(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_ROOM_CHARS {
        return Err(AppError::bad_request(format!(
            "Nama ruangan maksimal {MAX_ROOM_CHARS} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

fn validate_patch_room(field: PatchField<String>) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref value) = normalized
        && value.chars().count() > MAX_ROOM_CHARS
    {
        return Err(AppError::bad_request(format!(
            "Nama ruangan maksimal {MAX_ROOM_CHARS} karakter"
        )));
    }
    Ok(normalized)
}

impl CreateScheduleInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateSchedule, AppError> {
        Ok(ValidatedCreateSchedule {
            teaching_assignment_id: self.teaching_assignment_id,
            time_slot_id: self.time_slot_id,
            day: self.day,
            room: validate_optional_room(self.room)?,
        })
    }
}

impl UpdateScheduleInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateSchedule, AppError> {
        Ok(ValidatedUpdateSchedule {
            teaching_assignment_id: self.teaching_assignment_id,
            time_slot_id: self.time_slot_id,
            day: self.day,
            room: validate_patch_room(self.room)?,
        })
    }
}

impl BatchUpsertScheduleInput {
    pub(crate) fn validate(self) -> Result<ValidatedBatchUpsertSchedule, AppError> {
        let mut seen = HashSet::with_capacity(self.lessons.len());
        for lesson in &self.lessons {
            if !seen.insert(lesson.time_slot_id) {
                return Err(AppError::bad_request(
                    "Daftar pelajaran mengandung jam pelajaran duplikat",
                ));
            }
        }
        Ok(ValidatedBatchUpsertSchedule {
            day: self.day,
            lessons: self.lessons,
        })
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_schedule_inputs_xor_and_batch_dup_slot() -> TestResult {
        let id = Uuid::new_v4();
        assert_eq!(
            LessonsScope::from_xor(Some(id), None)?,
            LessonsScope::Classroom(id)
        );
        assert_eq!(
            LessonsScope::from_xor(None, Some(id))?,
            LessonsScope::Employee(id)
        );
        for pair in [(None, None), (Some(id), Some(id))] {
            assert_eq!(
                LessonsScope::from_xor(pair.0, pair.1)
                    .err()
                    .map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }

        let dup = BatchUpsertScheduleInput {
            day: Day::Monday,
            lessons: vec![
                BatchScheduleLessonInput {
                    time_slot_id: id,
                    subject_id: Uuid::new_v4(),
                },
                BatchScheduleLessonInput {
                    time_slot_id: id,
                    subject_id: Uuid::new_v4(),
                },
            ],
        }
        .validate();
        assert_eq!(
            dup.err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let cleared: UpdateScheduleInput = serde_json::from_str(r#"{"room":"  "}"#)?;
        assert_eq!(cleared.validate()?.room, PatchField::Clear);
        Ok(())
    }
}
