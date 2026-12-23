use std::collections::HashSet;

use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::patch::PatchField;

use super::dto_request::UpdateMyApplicationRequest;
use super::validation::{
    is_valid_mobile_phone, is_valid_nik, is_valid_nisn, is_valid_npsn, is_valid_postal_code,
    is_valid_region_code, is_valid_rt_rw,
};
use super::validation_rows::{
    check_max_len, check_patch_max_len, check_patch_pred, check_patch_range, validate_achievement,
    validate_parent, validate_scholarship,
};
use crate::shared::http_utils::require_date;

#[derive(Debug, Clone)]
pub struct ValidatedUpdateInput {
    pub birth_date: PatchField<Date>,
    pub parent_birth_dates: Vec<Option<Date>>,
}

fn validate_student_identity(
    req: &UpdateMyApplicationRequest,
) -> Result<PatchField<Date>, AppError> {
    check_max_len(req.full_name.as_deref(), 100, "fullName")?;
    check_patch_max_len(&req.nickname, 50, "nickname")?;
    check_patch_max_len(&req.birth_place, 100, "birthPlace")?;
    check_patch_pred(&req.nik, is_valid_nik, "nik")?;
    check_patch_pred(&req.nisn, is_valid_nisn, "nisn")?;
    check_patch_pred(
        &req.phone,
        is_valid_mobile_phone,
        "phone",
    )?;
    check_patch_range(&req.child_order, 1, 30, "childOrder")?;
    check_patch_range(&req.sibling_count, 0, 30, "siblingCount")?;
    check_patch_max_len(&req.hobby, 100, "hobby")?;
    check_patch_max_len(&req.aspiration, 100, "aspiration")?;
    match &req.birth_date {
        PatchField::Unchanged => Ok(PatchField::Unchanged),
        PatchField::Clear => Ok(PatchField::Clear),
        PatchField::Set(raw) => Ok(PatchField::Set(require_date(raw)?)),
    }
}

fn validate_student_address_and_school(req: &UpdateMyApplicationRequest) -> Result<(), AppError> {
    check_patch_max_len(&req.street, 255, "street")?;
    check_patch_pred(&req.rt, is_valid_rt_rw, "rt")?;
    check_patch_pred(&req.rw, is_valid_rt_rw, "rw")?;
    check_patch_pred(
        &req.postal_code,
        is_valid_postal_code,
        "postalCode",
    )?;
    for (code, field) in [
        (&req.province_code, "provinceCode"),
        (&req.regency_code, "regencyCode"),
        (&req.district_code, "districtCode"),
        (&req.village_code, "villageCode"),
    ] {
        check_patch_pred(code, is_valid_region_code, field)?;
    }
    check_patch_max_len(&req.previous_school_name, 200, "previousSchoolName")?;
    check_patch_pred(
        &req.previous_school_npsn,
        is_valid_npsn,
        "previousSchoolNpsn",
    )?;
    check_patch_max_len(&req.previous_school_address, 255, "previousSchoolAddress")?;
    check_patch_range(&req.graduation_year, 1990, 2100, "graduationYear")
}

pub fn validate_update_request(
    req: &UpdateMyApplicationRequest,
) -> Result<ValidatedUpdateInput, AppError> {
    let birth_date = validate_student_identity(req)?;
    validate_student_address_and_school(req)?;
    let mut parent_birth_dates = Vec::new();
    if let Some(parents) = &req.parents {
        if parents.len() > 3 {
            return Err(AppError::bad_request("TOO_MANY_PARENTS").with("max", 3));
        }
        let mut seen = HashSet::new();
        for parent in parents {
            if !seen.insert(parent.relation) {
                return Err(AppError::bad_request("DUPLICATE_PARENT_RELATION"));
            }
            parent_birth_dates.push(validate_parent(parent)?);
        }
    }
    if let Some(achievements) = &req.achievements {
        if achievements.len() > 20 {
            return Err(AppError::bad_request("TOO_MANY_ACHIEVEMENTS").with("max", 20));
        }
        for row in achievements {
            validate_achievement(row)?;
        }
    }
    if let Some(scholarships) = &req.scholarships {
        if scholarships.len() > 20 {
            return Err(AppError::bad_request("TOO_MANY_SCHOLARSHIPS").with("max", 20));
        }
        for row in scholarships {
            validate_scholarship(row)?;
        }
    }
    Ok(ValidatedUpdateInput {
        birth_date,
        parent_birth_dates,
    })
}
