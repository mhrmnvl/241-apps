use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::fields::{
    Parser, optional, parse_nik, parse_patch, parse_phone, parse_postal_code,
};
use platform_core::patch::PatchField;

use super::dto_request::{
    UpdateApplicationAchievementRequest, UpdateApplicationParentRequest,
    UpdateApplicationScholarshipRequest,
};
use super::validation::{is_valid_region_code, is_valid_rt_rw};
use crate::shared::http_utils::require_date;

pub(crate) fn check_max_len(val: Option<&str>, max: usize, field: &str) -> Result<(), AppError> {
    if let Some(s) = val
        && s.chars().count() > max
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", field)
            .with("max", max));
    }
    Ok(())
}

pub(crate) fn check_opt_pred(
    val: Option<&str>,
    pred: fn(&str) -> bool,
    field: &str,
) -> Result<(), AppError> {
    if let Some(s) = val
        && !pred(s)
    {
        return Err(AppError::bad_request("FIELD_INVALID").with("field", field));
    }
    Ok(())
}

pub(crate) fn check_range(
    val: Option<i32>,
    min: i32,
    max: i32,
    field: &str,
) -> Result<(), AppError> {
    if let Some(n) = val
        && !(min..=max).contains(&n)
    {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", field)
            .with("min", min)
            .with("max", max));
    }
    Ok(())
}

pub(crate) fn check_patch_max_len(
    val: &PatchField<String>,
    max: usize,
    field: &str,
) -> Result<(), AppError> {
    check_max_len(val.value().map(String::as_str), max, field)
}

pub(crate) fn check_patch_pred(
    val: &PatchField<String>,
    pred: fn(&str) -> bool,
    field: &str,
) -> Result<(), AppError> {
    check_opt_pred(val.value().map(String::as_str), pred, field)
}

pub(crate) fn normalize_patch(
    val: &mut PatchField<String>,
    parse: Parser,
    field: &str,
) -> Result<(), AppError> {
    *val = parse_patch(std::mem::take(val), None, parse).map_err(|e| e.at(field))?;
    Ok(())
}

fn normalize_opt(val: &mut Option<String>, parse: Parser, field: &str) -> Result<(), AppError> {
    *val = optional(val.as_deref(), parse).map_err(|e| e.at(field))?;
    Ok(())
}

pub(crate) fn check_patch_range(
    val: &PatchField<i32>,
    min: i32,
    max: i32,
    field: &str,
) -> Result<(), AppError> {
    check_range(val.value().copied(), min, max, field)
}

pub(crate) fn validate_parent(
    row: &mut UpdateApplicationParentRequest,
) -> Result<Option<Date>, AppError> {
    check_max_len(Some(&row.name), 100, "parentName")?;
    normalize_opt(&mut row.nik, parse_nik, "parentNik")?;
    check_max_len(row.birth_place.as_deref(), 100, "parentBirthPlace")?;
    normalize_opt(&mut row.phone, parse_phone, "parentPhone")?;
    check_max_len(row.street.as_deref(), 255, "parentStreet")?;
    check_opt_pred(row.rt.as_deref(), is_valid_rt_rw, "parentRt")?;
    check_opt_pred(row.rw.as_deref(), is_valid_rt_rw, "parentRw")?;
    normalize_opt(&mut row.postal_code, parse_postal_code, "parentPostalCode")?;
    for code in [
        row.province_code.as_deref(),
        row.regency_code.as_deref(),
        row.district_code.as_deref(),
        row.village_code.as_deref(),
    ] {
        check_opt_pred(code, is_valid_region_code, "parentRegion")?;
    }
    row.birth_date.as_deref().map(require_date).transpose()
}

pub(crate) fn validate_achievement(
    row: &UpdateApplicationAchievementRequest,
) -> Result<(), AppError> {
    check_range(Some(row.year), 1990, 2100, "achievementYear")?;
    if row.competition_name.trim().is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "competitionName"));
    }
    check_max_len(Some(&row.competition_name), 150, "competitionName")?;
    check_max_len(row.organizer.as_deref(), 150, "organizer")?;
    if row.rank.trim().is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "competitionRank"));
    }
    check_max_len(Some(&row.rank), 50, "competitionRank")
}

pub(crate) fn validate_scholarship(
    row: &UpdateApplicationScholarshipRequest,
) -> Result<(), AppError> {
    check_range(Some(row.year), 1990, 2100, "scholarshipYear")?;
    if row.scholarship_name.trim().is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "scholarshipName"));
    }
    check_max_len(Some(&row.scholarship_name), 150, "scholarshipName")?;
    if row.provider_name.trim().is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "scholarshipProvider"));
    }
    check_max_len(Some(&row.provider_name), 150, "scholarshipProvider")?;
    check_max_len(row.duration.as_deref(), 50, "scholarshipDuration")?;
    check_max_len(row.kip_number.as_deref(), 30, "kipNumber")?;
    if row.amount.is_some_and(|a| a < 0) {
        return Err(AppError::bad_request("FIELD_NEGATIVE").with("field", "scholarshipAmount"));
    }
    Ok(())
}
