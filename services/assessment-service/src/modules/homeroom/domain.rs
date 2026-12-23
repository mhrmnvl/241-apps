use std::cmp::Ordering;
use std::collections::HashSet;

use platform_core::error::AppError;
use uuid::Uuid;

use super::dtos::{HomeroomExtracurricularDto, HomeroomStudentInput, LeggerSubjectDto};
use crate::shared::rapor_layout::ArrangeableSubject;
use crate::shared::types::CocurricularLevel;

pub(crate) const HOMEROOM_ENROLLMENT_LIMIT: i64 = 200;

const MAX_SAVE_STUDENTS: usize = 500;
const MAX_EXTRACURRICULARS: usize = 20;
const MAX_NAME_LEN: usize = 100;
const MAX_NOTE_LEN: usize = 500;
const MAX_COCURRICULAR_NOTE_LEN: usize = 1000;
const MAX_PROMOTION_TARGET_LEN: usize = 50;

impl ArrangeableSubject for LeggerSubjectDto {
    fn subject_id(&self) -> Uuid {
        self.subject_id
    }

    fn subject_name(&self) -> &str {
        &self.name
    }
}

pub(crate) const fn cocurricular_predicate(level: CocurricularLevel) -> &'static str {
    match level {
        CocurricularLevel::Sb => "sangat baik",
        CocurricularLevel::B => "baik",
        CocurricularLevel::C => "cukup",
        CocurricularLevel::K => "perlu bimbingan",
    }
}

pub(crate) fn format_achievement_note(
    rank: Option<&str>,
    level: Option<&str>,
    field: Option<&str>,
) -> String {
    let parts: Vec<&str> = [rank, level, field]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        "-".to_owned()
    } else {
        parts.join(" · ")
    }
}

fn validate_extracurricular(item: &HomeroomExtracurricularDto) -> Result<(), AppError> {
    if item.name.is_empty() || item.name.chars().count() > MAX_NAME_LEN {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "extracurricularName")
            .with("min", 1)
            .with("max", 100));
    }
    if let Some(score) = item.score
        && (!score.is_finite() || !(0.0..=100.0).contains(&score))
    {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "extracurricularScore")
            .with("min", 0)
            .with("max", 100));
    }
    if item
        .description
        .as_deref()
        .is_some_and(|d| d.chars().count() > MAX_NOTE_LEN)
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "extracurricularDescription")
            .with("max", 500));
    }
    Ok(())
}

fn validate_student_notes(student: &HomeroomStudentInput) -> Result<(), AppError> {
    if student
        .homeroom_note
        .as_deref()
        .is_some_and(|n| n.chars().count() > MAX_NOTE_LEN)
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "homeroomNote")
            .with("max", 500));
    }
    if student
        .cocurricular_note
        .as_deref()
        .is_some_and(|n| n.chars().count() > MAX_COCURRICULAR_NOTE_LEN)
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "cocurricularNote")
            .with("max", 1000));
    }
    if student
        .promotion_target
        .as_deref()
        .is_some_and(|t| t.chars().count() > MAX_PROMOTION_TARGET_LEN)
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "promotionTarget")
            .with("max", 50));
    }
    Ok(())
}

fn validate_student_fields(student: &HomeroomStudentInput) -> Result<(), AppError> {
    if student.extracurriculars.len() > MAX_EXTRACURRICULARS {
        return Err(AppError::bad_request("TOO_MANY_EXTRACURRICULARS").with("max", 20));
    }
    for extra in &student.extracurriculars {
        validate_extracurricular(extra)?;
    }
    for days in [student.sick_days, student.excused_days, student.absent_days]
        .into_iter()
        .flatten()
    {
        if days < 0 {
            return Err(AppError::bad_request("FIELD_NEGATIVE").with("field", "absenceDays"));
        }
    }
    validate_student_notes(student)
}

pub(crate) fn validate_homeroom_save_inputs(
    students: &[HomeroomStudentInput],
    is_even_semester: bool,
) -> Result<(), AppError> {
    if students.len() > MAX_SAVE_STUDENTS {
        return Err(AppError::bad_request("TOO_MANY_STUDENTS").with("max", 500));
    }
    let mut seen = HashSet::with_capacity(students.len());
    for student in students {
        if !seen.insert(student.enrollment_id) {
            return Err(AppError::bad_request("DUPLICATE_STUDENT"));
        }
        validate_student_fields(student)?;
        let sets_promotion =
            student.promotion_status.is_some() || student.promotion_target.is_some();
        if sets_promotion && !is_even_semester {
            return Err(AppError::bad_request("PROMOTION_ONLY_IN_EVEN_SEMESTER"));
        }
    }
    Ok(())
}

pub(crate) fn cmp_name(a: Option<&str>, b: Option<&str>) -> Ordering {
    let left = a.unwrap_or("");
    let right = b.unwrap_or("");
    left.to_lowercase()
        .cmp(&right.to_lowercase())
        .then_with(|| left.cmp(right))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::types::PromotionStatus;

    fn sample_student(enrollment_id: Uuid) -> HomeroomStudentInput {
        HomeroomStudentInput {
            enrollment_id,
            extracurriculars: Vec::new(),
            worship_conduct: None,
            moral_conduct: None,
            diligence: None,
            discipline: None,
            neatness: None,
            cleanliness: None,
            sick_days: None,
            excused_days: None,
            absent_days: None,
            homeroom_note: None,
            cocurricular_note: None,
            promotion_status: None,
            promotion_target: None,
        }
    }

    #[test]
    fn achievement_note_joins_non_empty_parts_or_dash() {
        assert_eq!(
            format_achievement_note(Some("Juara 1"), Some("Provinsi"), Some("Sains")),
            "Juara 1 · Provinsi · Sains"
        );
        assert_eq!(format_achievement_note(None, Some(""), None), "-");
    }

    #[test]
    fn homeroom_save_validation_blocks_duplicates_and_odd_semester_promotion() {
        let id = Uuid::new_v4();
        assert!(
            validate_homeroom_save_inputs(&[sample_student(id), sample_student(id)], true).is_err()
        );
        let mut with_promo = sample_student(id);
        with_promo.promotion_status = Some(PromotionStatus::Promoted);
        assert!(validate_homeroom_save_inputs(&[with_promo.clone()], false).is_err());
        assert!(validate_homeroom_save_inputs(&[with_promo], true).is_ok());
    }
}
