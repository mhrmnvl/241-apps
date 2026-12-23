use std::collections::HashMap;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::student_lookup::RolloverCounts;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RolloverSemesterInput {
    pub(crate) source_semester_id: Uuid,
    pub(crate) target_semester_id: Uuid,
}

#[derive(Debug, Clone, Copy, Default, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RolloverCountsDto {
    pub(crate) created: i64,
    pub(crate) skipped: i64,
}

impl RolloverCountsDto {
    pub(crate) fn record(&mut self, was_created: bool) {
        if was_created {
            self.created += 1;
        } else {
            self.skipped += 1;
        }
    }
}

impl From<RolloverCounts> for RolloverCountsDto {
    fn from(value: RolloverCounts) -> Self {
        Self {
            created: value.created,
            skipped: value.skipped,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RolloverSummaryDto {
    pub(crate) classrooms: RolloverCountsDto,
    pub(crate) enrollments: RolloverCountsDto,
    pub(crate) supervisors: RolloverCountsDto,
    pub(crate) teaching_assignments: RolloverCountsDto,
    pub(crate) schedules: RolloverCountsDto,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SemesterRolloverRef {
    pub(crate) academic_year_id: Uuid,
    pub(crate) type_id: Uuid,
}

pub(crate) struct LocalRolloverOutput {
    pub(crate) classroom_id_map: HashMap<Uuid, Uuid>,
    pub(crate) classrooms: RolloverCountsDto,
    pub(crate) supervisors: RolloverCountsDto,
    pub(crate) teaching_assignments: RolloverCountsDto,
    pub(crate) schedules: RolloverCountsDto,
}

pub(crate) fn validate_distinct_semesters(
    source_id: Uuid,
    target_id: Uuid,
) -> Result<(), AppError> {
    if source_id == target_id {
        return Err(AppError::bad_request(
            "Semester asal dan semester tujuan harus berbeda",
        ));
    }
    Ok(())
}

pub(crate) fn validate_semester_pair(
    source: &SemesterRolloverRef,
    target: &SemesterRolloverRef,
) -> Result<(), AppError> {
    if source.academic_year_id != target.academic_year_id {
        return Err(AppError::bad_request(
            "Pindah semester hanya untuk tahun ajaran yang sama. Gunakan kenaikan kelas untuk pindah tahun ajaran.",
        ));
    }
    if source.type_id == target.type_id {
        return Err(AppError::bad_request(
            "Semester asal dan semester tujuan harus berbeda jenis, misalnya Ganjil ke Genap",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use http::StatusCode;
    use uuid::Uuid;

    use super::{SemesterRolloverRef, validate_distinct_semesters, validate_semester_pair};

    #[test]
    fn rejects_same_semester_ids() {
        let id = Uuid::new_v4();
        let err = validate_distinct_semesters(id, id).err();
        assert_eq!(
            err.as_ref()
                .map(platform_core::error::AppError::status_code),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            err.map(|e| e.to_string()).as_deref(),
            Some("Semester asal dan semester tujuan harus berbeda")
        );
    }

    #[test]
    fn rejects_cross_year_and_same_type_pairs() {
        let y1 = Uuid::new_v4();
        let y2 = Uuid::new_v4();
        let t1 = Uuid::new_v4();
        let t2 = Uuid::new_v4();
        let s1 = SemesterRolloverRef {
            academic_year_id: y1,
            type_id: t1,
        };
        let s_other_year = SemesterRolloverRef {
            academic_year_id: y2,
            type_id: t2,
        };
        let s_same_type = SemesterRolloverRef {
            academic_year_id: y1,
            type_id: t1,
        };
        let s_valid = SemesterRolloverRef {
            academic_year_id: y1,
            type_id: t2,
        };

        let cross_err = validate_semester_pair(&s1, &s_other_year).err();
        assert_eq!(
            cross_err
                .as_ref()
                .map(platform_core::error::AppError::status_code),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            cross_err.map(|e| e.to_string()).as_deref(),
            Some(
                "Pindah semester hanya untuk tahun ajaran yang sama. Gunakan kenaikan kelas untuk pindah tahun ajaran."
            )
        );

        let same_type_err = validate_semester_pair(&s1, &s_same_type).err();
        assert_eq!(
            same_type_err
                .as_ref()
                .map(platform_core::error::AppError::status_code),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            same_type_err.map(|e| e.to_string()).as_deref(),
            Some("Semester asal dan semester tujuan harus berbeda jenis, misalnya Ganjil ke Genap")
        );
        assert!(validate_semester_pair(&s1, &s_valid).is_ok());
    }
}
