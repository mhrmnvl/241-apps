use std::collections::HashSet;

use serde::Deserialize;
use service_kit::error::AppError;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::day::Day;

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
            _ => Err(AppError::bad_request("CLASSROOM_OR_EMPLOYEE_REQUIRED")),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_field_names,
    reason = "The lesson request identifies the slot, subject, and teaching assignment by ID"
)]
pub(crate) struct BatchScheduleLessonInput {
    pub teaching_assignment_id: Option<Uuid>,
    pub time_slot_id: Uuid,
    pub subject_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchUpsertScheduleInput {
    pub day: Day,
    pub semester_id: Option<Uuid>,
    pub lessons: Vec<BatchScheduleLessonInput>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedBatchUpsertSchedule {
    pub day: Day,
    pub semester_id: Option<Uuid>,
    pub lessons: Vec<BatchScheduleLessonInput>,
}

impl BatchUpsertScheduleInput {
    pub(crate) fn validate(self) -> Result<ValidatedBatchUpsertSchedule, AppError> {
        let mut seen = HashSet::with_capacity(self.lessons.len());
        for lesson in &self.lessons {
            if !seen.insert(lesson.time_slot_id) {
                return Err(AppError::bad_request("DUPLICATE_LESSON_SLOT"));
            }
        }
        Ok(ValidatedBatchUpsertSchedule {
            day: self.day,
            semester_id: self.semester_id,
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
            semester_id: None,
            lessons: vec![
                BatchScheduleLessonInput {
                    teaching_assignment_id: None,
                    time_slot_id: id,
                    subject_id: Uuid::new_v4(),
                },
                BatchScheduleLessonInput {
                    teaching_assignment_id: None,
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
        Ok(())
    }
}
