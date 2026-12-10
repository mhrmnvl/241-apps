use std::collections::HashSet;

use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::shared::types::AssessmentType;

pub(crate) const ASSESSMENT_WEIGHT_TOTAL: f64 = 100.0;
const WEIGHT_EPSILON: f64 = 1e-6;
const MAX_ITEM_NAME_CHARS: usize = 100;
const MAX_MATERIAL_CHARS: usize = 500;

pub(crate) const ITEM_NAME_CONFLICT_MSG: &str =
    "Nama penilaian sudah dipakai di kelas dan mapel ini";
pub(crate) const ITEM_NAME_REQUIRED_MSG: &str = "Nama penilaian wajib diisi";

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WeightEntry {
    pub assessment_type: AssessmentType,
    pub weight: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateItem {
    pub teaching_assignment_id: Uuid,
    pub name: String,
    pub assessment_type: AssessmentType,
    pub weight: f64,
    pub max_score: f64,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub assessment_date: Option<NaiveDate>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateItem {
    pub name: Option<String>,
    pub assessment_type: Option<AssessmentType>,
    pub weight: Option<f64>,
    pub max_score: Option<f64>,
    pub material: PatchField<String>,
    pub kktp: PatchField<i32>,
    pub assessment_date: PatchField<NaiveDate>,
}

pub(crate) fn validate_item_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(ITEM_NAME_REQUIRED_MSG));
    }
    if trimmed.chars().count() > MAX_ITEM_NAME_CHARS {
        return Err(AppError::bad_request(
            "Nama penilaian maksimal 100 karakter",
        ));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn validate_item_weight(weight: f64) -> Result<f64, AppError> {
    if !weight.is_finite() || weight <= 0.0 {
        return Err(AppError::bad_request("Bobot penilaian harus lebih dari 0"));
    }
    Ok(weight)
}

pub(crate) fn validate_item_max_score(max_score: f64) -> Result<f64, AppError> {
    if !max_score.is_finite() || !(1.0..=100.0).contains(&max_score) {
        return Err(AppError::bad_request(
            "Nilai maksimal harus antara 1 sampai 100",
        ));
    }
    Ok(max_score)
}

pub(crate) fn validate_material(raw: Option<String>) -> Result<Option<String>, AppError> {
    if let Some(ref val) = raw
        && val.chars().count() > MAX_MATERIAL_CHARS
    {
        return Err(AppError::bad_request(
            "Materi penilaian maksimal 500 karakter",
        ));
    }
    Ok(raw)
}

pub(crate) fn validate_patch_material(
    field: PatchField<String>,
) -> Result<PatchField<String>, AppError> {
    if let PatchField::Set(ref val) = field
        && val.chars().count() > MAX_MATERIAL_CHARS
    {
        return Err(AppError::bad_request(
            "Materi penilaian maksimal 500 karakter",
        ));
    }
    Ok(field)
}

pub(crate) fn validate_kktp(kktp: Option<i32>) -> Result<Option<i32>, AppError> {
    if let Some(val) = kktp
        && !(0..=100).contains(&val)
    {
        return Err(AppError::bad_request("KKTP harus antara 0 sampai 100"));
    }
    Ok(kktp)
}

pub(crate) fn validate_patch_kktp(field: PatchField<i32>) -> Result<PatchField<i32>, AppError> {
    if let PatchField::Set(val) = field
        && !(0..=100).contains(&val)
    {
        return Err(AppError::bad_request("KKTP harus antara 0 sampai 100"));
    }
    Ok(field)
}

pub(crate) fn parse_optional_date(raw: Option<String>) -> Result<Option<NaiveDate>, AppError> {
    raw.map(|val| parse_date(&val)).transpose()
}

pub(crate) fn parse_patch_date(
    field: PatchField<String>,
) -> Result<PatchField<NaiveDate>, AppError> {
    match field {
        PatchField::Unchanged => Ok(PatchField::Unchanged),
        PatchField::Clear => Ok(PatchField::Clear),
        PatchField::Set(raw) => Ok(PatchField::Set(parse_date(&raw)?)),
    }
}

fn parse_date(raw: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Format tanggal harus YYYY-MM-DD"))
}

pub(crate) fn validate_weights(entries: &[WeightEntry]) -> Result<Vec<WeightEntry>, AppError> {
    if entries.is_empty() || entries.len() > 5 {
        return Err(AppError::bad_request(
            "Jumlah tipe bobot harus antara 1 sampai 5",
        ));
    }
    let mut seen = HashSet::with_capacity(entries.len());
    let mut total = 0.0;
    for entry in entries {
        if !seen.insert(entry.assessment_type) {
            return Err(AppError::bad_request(format!(
                "Assessment type {} is listed more than once",
                entry.assessment_type.as_str()
            )));
        }
        if !entry.weight.is_finite() || !(0.0..=100.0).contains(&entry.weight) {
            return Err(AppError::bad_request(
                "Bobot tiap tipe harus antara 0 sampai 100",
            ));
        }
        total += entry.weight;
    }
    if (total - ASSESSMENT_WEIGHT_TOTAL).abs() > WEIGHT_EPSILON {
        return Err(AppError::bad_request(format!(
            "Assessment weights must total {ASSESSMENT_WEIGHT_TOTAL}, received {total}"
        )));
    }
    Ok(entries.iter().copied().filter(|e| e.weight > 0.0).collect())
}

pub(crate) fn assert_score_in_range(score: Option<f64>, max_score: f64) -> Result<(), AppError> {
    let Some(val) = score else {
        return Ok(());
    };
    if !val.is_finite() || val < 0.0 || val > max_score {
        return Err(AppError::bad_request(format!(
            "Score {val} is outside the range 0-{max_score} allowed by this assessment item"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weight_validation_enforces_sum_100_and_unique_types() {
        let valid = validate_weights(&[
            WeightEntry {
                assessment_type: AssessmentType::Daily,
                weight: 33.33,
            },
            WeightEntry {
                assessment_type: AssessmentType::Midterm,
                weight: 33.33,
            },
            WeightEntry {
                assessment_type: AssessmentType::Final,
                weight: 33.34,
            },
            WeightEntry {
                assessment_type: AssessmentType::Practical,
                weight: 0.0,
            },
        ]);
        assert!(matches!(valid, Ok(rows) if rows.len() == 3));
        assert!(
            validate_weights(&[WeightEntry {
                assessment_type: AssessmentType::Daily,
                weight: 99.0
            }])
            .is_err()
        );
        assert!(
            validate_weights(&[
                WeightEntry {
                    assessment_type: AssessmentType::Daily,
                    weight: 50.0
                },
                WeightEntry {
                    assessment_type: AssessmentType::Daily,
                    weight: 50.0
                },
            ])
            .is_err()
        );
    }

    #[test]
    fn score_range_and_item_validators_enforce_bounds() {
        assert!(assert_score_in_range(Some(100.0), 100.0).is_ok());
        assert!(assert_score_in_range(Some(-0.1), 100.0).is_err());
        assert!(assert_score_in_range(Some(81.0), 80.0).is_err());
        assert!(validate_item_name("   ").is_err());
        assert!(validate_material(Some("a".repeat(501))).is_err());
        assert!(validate_kktp(Some(101)).is_err());
        assert!(validate_kktp(Some(-1)).is_err());
    }
}
