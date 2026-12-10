use std::cmp::Ordering;
use std::collections::HashSet;

use platform_core::error::AppError;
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
        Err(AppError::bad_request("Dimensi kokurikuler tidak dikenal"))
    }
}

pub(crate) fn validate_description(raw: &str) -> Result<String, AppError> {
    if raw.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(AppError::bad_request(
            "Deskripsi kegiatan maksimal 255 karakter",
        ));
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("Deskripsi kegiatan wajib diisi"));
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
        return Err(AppError::bad_request(
            "Maksimal 500 data nilai kokurikuler per permintaan",
        ));
    }
    if inputs
        .iter()
        .any(|row| !members.contains(&row.enrollment_id))
    {
        return Err(AppError::bad_request(
            "Nilai hanya bisa diisi untuk siswa di kelas ini",
        ));
    }
    Ok(())
}

pub(crate) fn dedup_teacher_ids(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_TEACHERS_PER_CLASS {
        return Err(AppError::bad_request(
            "Maksimal 50 guru kokurikuler per kelas",
        ));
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

fn split_chunk(s: &str) -> Option<(bool, &str, &str)> {
    let first = s.chars().next()?;
    let is_num = first.is_ascii_digit();
    let idx = s
        .char_indices()
        .find(|&(_, ch)| ch.is_ascii_digit() != is_num)
        .map_or(s.len(), |(i, _)| i);
    Some((is_num, &s[..idx], &s[idx..]))
}

fn cmp_numeric_chunk(a: &str, b: &str) -> Ordering {
    let a_trim = a.trim_start_matches('0');
    let b_trim = b.trim_start_matches('0');
    a_trim
        .len()
        .cmp(&b_trim.len())
        .then_with(|| a_trim.cmp(b_trim))
        .then_with(|| a.len().cmp(&b.len()))
}

fn natural_cmp(mut a: &str, mut b: &str) -> Ordering {
    loop {
        match (split_chunk(a), split_chunk(b)) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some((a_num, a_part, a_rest)), Some((b_num, b_part, b_rest))) => {
                let ord = if a_num && b_num {
                    cmp_numeric_chunk(a_part, b_part)
                } else {
                    a_part
                        .to_lowercase()
                        .cmp(&b_part.to_lowercase())
                        .then_with(|| a_part.cmp(b_part))
                };
                if ord != Ordering::Equal {
                    return ord;
                }
                a = a_rest;
                b = b_rest;
            }
        }
    }
}

pub(crate) fn sort_classrooms(rows: &mut [CocurricularClassroomDto]) {
    rows.sort_by(|a, b| natural_cmp(&a.code, &b.code).then_with(|| a.id.cmp(&b.id)));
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
}
