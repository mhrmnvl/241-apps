use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MAX_CREATE_CLASSROOMS: usize = 100;
pub(crate) const MAX_BY_IDS: usize = 500;
pub(crate) const MIN_PASSING_SCORE: i32 = 0;
pub(crate) const MAX_PASSING_SCORE: i32 = 100;

#[expect(
    clippy::struct_field_names,
    reason = "filter fields mirror employeeId, classroomId, subjectId, semesterId"
)]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct TeachingAssignmentListFilter {
    pub employee_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub subject_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateTeachingAssignmentInput {
    pub employee_id: Uuid,
    pub classroom_ids: Vec<Uuid>,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateTeachingAssignment {
    pub employee_id: Uuid,
    pub classroom_ids: Vec<Uuid>,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateTeachingAssignmentInput {
    pub employee_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub subject_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<i32>)]
    pub passing_score: PatchField<i32>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateTeachingAssignment {
    pub employee_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub subject_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub passing_score: PatchField<i32>,
}

fn dedup_ordered(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        if seen.insert(id) {
            out.push(id);
        }
    }
    out
}

impl CreateTeachingAssignmentInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateTeachingAssignment, AppError> {
        if self.classroom_ids.is_empty() {
            return Err(AppError::bad_request(
                "Daftar kelas penugasan mengajar tidak boleh kosong",
            ));
        }
        if self.classroom_ids.len() > MAX_CREATE_CLASSROOMS {
            return Err(AppError::bad_request(format!(
                "Maksimal {MAX_CREATE_CLASSROOMS} kelas per permintaan penugasan mengajar"
            )));
        }
        Ok(ValidatedCreateTeachingAssignment {
            employee_id: self.employee_id,
            classroom_ids: dedup_ordered(&self.classroom_ids),
            subject_id: self.subject_id,
            semester_id: self.semester_id,
        })
    }
}

impl UpdateTeachingAssignmentInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateTeachingAssignment, AppError> {
        if let PatchField::Set(score) = self.passing_score
            && !(MIN_PASSING_SCORE..=MAX_PASSING_SCORE).contains(&score)
        {
            return Err(AppError::bad_request(format!(
                "KKM harus antara {MIN_PASSING_SCORE} dan {MAX_PASSING_SCORE}"
            )));
        }
        Ok(ValidatedUpdateTeachingAssignment {
            employee_id: self.employee_id,
            classroom_id: self.classroom_id,
            subject_id: self.subject_id,
            semester_id: self.semester_id,
            passing_score: self.passing_score,
        })
    }
}

pub(crate) fn validate_ids_batch(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_BY_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_BY_IDS} ID penugasan mengajar per permintaan"
        )));
    }
    Ok(dedup_ordered(ids))
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_create_dedup_and_ids_batch() -> TestResult {
        let emp = Uuid::new_v4();
        let c1 = Uuid::new_v4();
        let c2 = Uuid::new_v4();
        let subj = Uuid::new_v4();
        let sem = Uuid::new_v4();

        let created = CreateTeachingAssignmentInput {
            employee_id: emp,
            classroom_ids: vec![c1, c2, c1],
            subject_id: subj,
            semester_id: sem,
        }
        .validate()?;
        assert_eq!(created.classroom_ids, vec![c1, c2]);

        for ids in [Vec::new(), (0..101).map(|_| Uuid::new_v4()).collect()] {
            let err = CreateTeachingAssignmentInput {
                employee_id: emp,
                classroom_ids: ids,
                subject_id: subj,
                semester_id: sem,
            }
            .validate();
            assert_eq!(
                err.err().map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }

        let over_ids: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_ids_batch(&over_ids).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }

    #[test]
    fn validates_patch_passing_score() -> TestResult {
        let cleared: UpdateTeachingAssignmentInput =
            serde_json::from_str(r#"{"passingScore":null}"#)?;
        assert_eq!(cleared.validate()?.passing_score, PatchField::Clear);

        let unchanged: UpdateTeachingAssignmentInput = serde_json::from_str("{}")?;
        assert_eq!(unchanged.validate()?.passing_score, PatchField::Unchanged);

        let set_zero: UpdateTeachingAssignmentInput =
            serde_json::from_str(r#"{"passingScore":0}"#)?;
        assert_eq!(set_zero.validate()?.passing_score, PatchField::Set(0));

        for raw in [r#"{"passingScore":-1}"#, r#"{"passingScore":101}"#] {
            let input: UpdateTeachingAssignmentInput = serde_json::from_str(raw)?;
            assert_eq!(
                input.validate().err().map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }
        Ok(())
    }
}
