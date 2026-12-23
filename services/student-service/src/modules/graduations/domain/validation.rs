use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::{
    BulkGraduateInput, BulkGraduationHeldStudentInput, BulkGraduationStudentInput,
    CreateStudentGraduationInput, MAX_BULK_HELD, MAX_BULK_STUDENTS, MAX_CERTIFICATE_NO_LEN,
    MAX_HOLD_REASON_LEN, UpdateStudentGraduationInput, ValidatedBulkGraduate, ValidatedBulkHold,
    ValidatedBulkStudent, ValidatedCreateGraduation, ValidatedUpdateGraduation,
};
use crate::shared::date::require_date;

impl CreateStudentGraduationInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateGraduation, AppError> {
        let graduation_date = self
            .graduation_date
            .as_deref()
            .map(require_date)
            .transpose()?;
        let certificate_no = normalize_optional_limited(
            self.certificate_no,
            MAX_CERTIFICATE_NO_LEN,
            "certificateNo",
        )?;
        let note = normalize_optional_text(self.note);
        Ok(ValidatedCreateGraduation {
            student_id: self.student_id,
            academic_year_id: self.academic_year_id,
            graduation_date,
            certificate_no,
            note,
        })
    }
}

impl UpdateStudentGraduationInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateGraduation, AppError> {
        let graduation_date = match self.graduation_date {
            PatchField::Unchanged => PatchField::Unchanged,
            PatchField::Clear => PatchField::Clear,
            PatchField::Set(raw) => PatchField::Set(require_date(&raw)?),
        };
        let certificate_no = match self.certificate_no.normalize() {
            PatchField::Unchanged => PatchField::Unchanged,
            PatchField::Clear => PatchField::Clear,
            PatchField::Set(val) => {
                if val.chars().count() > MAX_CERTIFICATE_NO_LEN {
                    return Err(AppError::bad_request(format!(
                        "certificateNo maksimal {MAX_CERTIFICATE_NO_LEN} karakter"
                    )));
                }
                PatchField::Set(val)
            }
        };
        Ok(ValidatedUpdateGraduation {
            academic_year_id: self.academic_year_id,
            graduation_date,
            certificate_no,
            note: self.note.normalize(),
        })
    }
}

impl BulkGraduateInput {
    pub(crate) fn validate(self) -> Result<ValidatedBulkGraduate, AppError> {
        if self.students.is_empty() || self.students.len() > MAX_BULK_STUDENTS {
            return Err(AppError::bad_request(format!(
                "students harus berisi 1 sampai {MAX_BULK_STUDENTS} siswa"
            )));
        }
        if self.held.len() > MAX_BULK_HELD {
            return Err(AppError::bad_request(format!(
                "held maksimal {MAX_BULK_HELD} siswa"
            )));
        }
        let graduation_date = self
            .graduation_date
            .as_deref()
            .map(require_date)
            .transpose()?;
        let (students, student_ids) = validate_bulk_students(self.students)?;
        let held = validate_bulk_holds(self.held, &student_ids)?;
        Ok(ValidatedBulkGraduate {
            graduation_date,
            students,
            held,
        })
    }
}

fn validate_bulk_students(
    items: Vec<BulkGraduationStudentInput>,
) -> Result<(Vec<ValidatedBulkStudent>, HashSet<Uuid>), AppError> {
    let mut seen = HashSet::with_capacity(items.len());
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if !seen.insert(item.student_id) {
            return Err(AppError::bad_request(
                "Ada siswa yang dipilih lebih dari sekali",
            ));
        }
        let certificate_no = normalize_optional_limited(
            item.certificate_no,
            MAX_CERTIFICATE_NO_LEN,
            "certificateNo",
        )?;
        out.push(ValidatedBulkStudent {
            student_id: item.student_id,
            certificate_no,
            note: normalize_optional_text(item.note),
        });
    }
    Ok((out, seen))
}

fn validate_bulk_holds(
    items: Vec<BulkGraduationHeldStudentInput>,
    student_ids: &HashSet<Uuid>,
) -> Result<Vec<ValidatedBulkHold>, AppError> {
    let mut seen = HashSet::with_capacity(items.len());
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if !seen.insert(item.student_id) {
            return Err(AppError::bad_request(
                "Ada siswa yang tercantum lebih dari sekali di daftar tidak lulus",
            ));
        }
        if student_ids.contains(&item.student_id) {
            return Err(AppError::bad_request(
                "Ada siswa yang tercantum sebagai lulus dan tidak lulus sekaligus",
            ));
        }
        let reason = item.reason.trim();
        let len = reason.chars().count();
        if len == 0 || len > MAX_HOLD_REASON_LEN {
            return Err(AppError::bad_request(format!(
                "reason harus berisi 1 sampai {MAX_HOLD_REASON_LEN} karakter"
            )));
        }
        out.push(ValidatedBulkHold {
            student_id: item.student_id,
            reason: reason.to_owned(),
        });
    }
    Ok(out)
}

fn normalize_optional_text(raw: Option<String>) -> Option<String> {
    raw.and_then(|value| {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        }
    })
}

fn normalize_optional_limited(
    raw: Option<String>,
    max_len: usize,
    field: &str,
) -> Result<Option<String>, AppError> {
    let Some(value) = normalize_optional_text(raw) else {
        return Ok(None);
    };
    if value.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{field} maksimal {max_len} karakter"
        )));
    }
    Ok(Some(value))
}
