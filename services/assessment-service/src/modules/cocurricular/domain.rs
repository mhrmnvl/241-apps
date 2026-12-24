use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::text::{class_cmp, natural_cmp};
use uuid::Uuid;

use super::dtos::{
    CocurricularClassroomDto, CocurricularDimensionDto, CocurricularLevelInput,
    CocurricularStudentDto, CreateCocurricularActivityRequest, UpdateCocurricularActivityRequest,
};

pub(crate) const MAX_DESCRIPTION_LEN: usize = 255;
pub(crate) const MAX_SCORES_PER_SAVE: usize = 500;
pub(crate) const MAX_TEACHERS_PER_CLASS: usize = 50;

pub(crate) const COCURRICULAR_DIMENSIONS: &[(&str, &str)] = &[
    ("Panca Cinta", "Cinta Allah dan Rasul-Nya"),
    ("Panca Cinta", "Cinta Ilmu"),
    ("Panca Cinta", "Cinta Lingkungan"),
    ("Panca Cinta", "Cinta Diri dan Sesama"),
    ("Panca Cinta", "Cinta Tanah Air"),
    ("DPL", "Keimanan dan Ketakwaan terhadap Tuhan YME"),
    ("DPL", "Kewargaan"),
    ("DPL", "Penalaran Kritis"),
    ("DPL", "Kreativitas"),
    ("DPL", "Kolaborasi"),
    ("DPL", "Kemandirian"),
    ("DPL", "Kesehatan"),
    ("DPL", "Komunikasi"),
];

pub(crate) fn all_dimensions() -> Vec<CocurricularDimensionDto> {
    COCURRICULAR_DIMENSIONS
        .iter()
        .map(|&(group, label)| CocurricularDimensionDto {
            group: group.to_owned(),
            label: label.to_owned(),
        })
        .collect()
}

pub(crate) fn validate_dimension(dimension: &str) -> Result<(), AppError> {
    let valid = COCURRICULAR_DIMENSIONS
        .iter()
        .any(|&(_, label)| label == dimension);
    if valid {
        Ok(())
    } else {
        Err(AppError::bad_request("UNKNOWN_COCURRICULAR_DIMENSION"))
    }
}

pub(crate) fn validate_description(raw: &str) -> Result<String, AppError> {
    if raw.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "activityDescription")
            .with("max", 255));
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "activityDescription"));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn validate_create_activity(
    req: CreateCocurricularActivityRequest,
) -> Result<(String, String), AppError> {
    validate_dimension(&req.dimension)?;
    let description = validate_description(&req.description)?;
    Ok((req.dimension, description))
}

pub(crate) fn validate_update_activity(
    req: UpdateCocurricularActivityRequest,
) -> Result<(Option<String>, Option<String>), AppError> {
    if let Some(dim) = req.dimension.as_deref() {
        validate_dimension(dim)?;
    }
    let description = req
        .description
        .as_deref()
        .map(validate_description)
        .transpose()?;
    Ok((req.dimension, description))
}

pub(crate) fn validate_save_scores(
    inputs: &[CocurricularLevelInput],
    members: &HashSet<Uuid>,
) -> Result<(), AppError> {
    if inputs.len() > MAX_SCORES_PER_SAVE {
        return Err(AppError::bad_request("TOO_MANY_ROWS").with("max", 500));
    }
    if inputs
        .iter()
        .any(|row| !members.contains(&row.enrollment_id))
    {
        return Err(AppError::bad_request("STUDENT_NOT_IN_CLASS"));
    }
    Ok(())
}

pub(crate) fn dedup_teacher_ids(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_TEACHERS_PER_CLASS {
        return Err(AppError::bad_request("TOO_MANY_COCURRICULAR_TEACHERS").with("max", 50));
    }
    let mut seen = HashSet::with_capacity(ids.len());
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if seen.insert(id) {
            unique.push(id);
        }
    }
    Ok(unique)
}

pub(crate) fn sort_classrooms(rows: &mut [CocurricularClassroomDto]) {
    rows.sort_by(|a, b| class_cmp(&a.code, &b.code).then_with(|| a.id.cmp(&b.id)));
}

pub(crate) fn sort_students(rows: &mut [CocurricularStudentDto]) {
    rows.sort_by(|a, b| {
        natural_cmp(
            a.student_name.as_deref().unwrap_or(""),
            b.student_name.as_deref().unwrap_or(""),
        )
        .then_with(|| a.enrollment_id.cmp(&b.enrollment_id))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimensions_catalog_has_13_entries_and_validates_strictly() {
        assert_eq!(all_dimensions().len(), 13);
        assert!(validate_dimension("Cinta Allah dan Rasul-Nya").is_ok());
        assert!(validate_dimension("Komunikasi").is_ok());
        assert!(validate_dimension("Unknown").is_err());
    }

    #[test]
    fn description_and_teachers_validators_enforce_bounds() {
        assert!(validate_description("   ").is_err());
        assert!(validate_description(&"a".repeat(256)).is_err());
        assert_eq!(
            validate_description("  Kerja bakti  ").ok().as_deref(),
            Some("Kerja bakti")
        );
        let id1 = Uuid::new_v4();
        let id2 = Uuid::new_v4();
        assert_eq!(
            dedup_teacher_ids(&[id1, id1, id2]).ok(),
            Some(vec![id1, id2])
        );
        let too_many: Vec<Uuid> = (0..51).map(|_| Uuid::new_v4()).collect();
        assert!(dedup_teacher_ids(&too_many).is_err());
    }

    #[test]
    fn classes_are_listed_by_grade_level() {
        let mut rows: Vec<CocurricularClassroomDto> = ["VIII-A", "IX-B", "VII-10", "VII-2", "IX-A"]
            .map(|code| CocurricularClassroomDto {
                id: Uuid::new_v4(),
                code: code.to_owned(),
                grade_id: None,
                grade_name: None,
                grade_level: None,
                activity_count: 0,
                can_manage: false,
            })
            .into();
        sort_classrooms(&mut rows);
        let codes: Vec<&str> = rows.iter().map(|row| row.code.as_str()).collect();
        assert_eq!(codes, ["VII-2", "VII-10", "VIII-A", "IX-A", "IX-B"]);
    }
}
