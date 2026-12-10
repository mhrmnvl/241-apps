use std::collections::HashSet;

use chrono::NaiveDate;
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
use crate::shared::http_utils::parse_flexible_date;

#[derive(Debug, Clone)]
pub struct ValidatedUpdateInput {
    pub birth_date: PatchField<NaiveDate>,
    pub parent_birth_dates: Vec<Option<NaiveDate>>,
}

fn validate_student_identity(
    req: &UpdateMyApplicationRequest,
) -> Result<PatchField<NaiveDate>, AppError> {
    check_max_len(req.full_name.as_deref(), 100, "Nama lengkap")?;
    check_patch_max_len(&req.nickname, 50, "Nama panggilan")?;
    check_patch_max_len(&req.birth_place, 100, "Tempat lahir")?;
    check_patch_pred(&req.nik, is_valid_nik, "NIK harus 16 digit angka")?;
    check_patch_pred(&req.nisn, is_valid_nisn, "NISN harus 10 digit angka")?;
    check_patch_pred(
        &req.phone,
        is_valid_mobile_phone,
        "No. HP harus berupa nomor seluler Indonesia yang valid",
    )?;
    check_patch_range(&req.child_order, 1, 30, "Anak ke")?;
    check_patch_range(&req.sibling_count, 0, 30, "Jumlah saudara")?;
    check_patch_max_len(&req.hobby, 100, "Hobi")?;
    check_patch_max_len(&req.aspiration, 100, "Cita-cita")?;
    match &req.birth_date {
        PatchField::Unchanged => Ok(PatchField::Unchanged),
        PatchField::Clear => Ok(PatchField::Clear),
        PatchField::Set(raw) => Ok(PatchField::Set(parse_flexible_date(raw)?)),
    }
}

fn validate_student_address_and_school(req: &UpdateMyApplicationRequest) -> Result<(), AppError> {
    check_patch_max_len(&req.street, 255, "Alamat jalan")?;
    check_patch_pred(&req.rt, is_valid_rt_rw, "RT harus 1 sampai 3 digit")?;
    check_patch_pred(&req.rw, is_valid_rt_rw, "RW harus 1 sampai 3 digit")?;
    check_patch_pred(
        &req.postal_code,
        is_valid_postal_code,
        "Kode pos harus 5 digit",
    )?;
    for (code, msg) in [
        (&req.province_code, "Kode provinsi tidak valid"),
        (&req.regency_code, "Kode kabupaten/kota tidak valid"),
        (&req.district_code, "Kode kecamatan tidak valid"),
        (&req.village_code, "Kode desa/kelurahan tidak valid"),
    ] {
        check_patch_pred(code, is_valid_region_code, msg)?;
    }
    check_patch_max_len(&req.previous_school_name, 200, "Nama sekolah asal")?;
    check_patch_pred(
        &req.previous_school_npsn,
        is_valid_npsn,
        "NPSN sekolah asal harus 8 digit",
    )?;
    check_patch_max_len(&req.previous_school_address, 255, "Alamat sekolah asal")?;
    check_patch_range(&req.graduation_year, 1990, 2100, "Tahun lulus")
}

pub fn validate_update_request(
    req: &UpdateMyApplicationRequest,
) -> Result<ValidatedUpdateInput, AppError> {
    let birth_date = validate_student_identity(req)?;
    validate_student_address_and_school(req)?;
    let mut parent_birth_dates = Vec::new();
    if let Some(parents) = &req.parents {
        if parents.len() > 3 {
            return Err(AppError::bad_request("Data orang tua/wali maksimal 3"));
        }
        let mut seen = HashSet::new();
        for parent in parents {
            if !seen.insert(parent.relation) {
                return Err(AppError::bad_request(
                    "Hubungan orang tua/wali tidak boleh ganda",
                ));
            }
            parent_birth_dates.push(validate_parent(parent)?);
        }
    }
    if let Some(achievements) = &req.achievements {
        if achievements.len() > 20 {
            return Err(AppError::bad_request("Data prestasi maksimal 20"));
        }
        for row in achievements {
            validate_achievement(row)?;
        }
    }
    if let Some(scholarships) = &req.scholarships {
        if scholarships.len() > 20 {
            return Err(AppError::bad_request("Data beasiswa maksimal 20"));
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
