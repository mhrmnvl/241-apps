use std::collections::HashSet;

use chrono::NaiveDate;
use platform_core::error::AppError;

use super::dto_request::UpdateMyApplicationRequest;
use super::validation::{
    is_valid_mobile_phone, is_valid_nik, is_valid_nisn, is_valid_npsn, is_valid_postal_code,
    is_valid_region_code, is_valid_rt_rw,
};
use super::validation_rows::{
    check_max_len, check_opt_pred, check_range, validate_achievement, validate_parent,
    validate_scholarship,
};
use crate::shared::http_utils::parse_flexible_date;

#[derive(Debug, Clone)]
pub struct ValidatedUpdateInput {
    pub birth_date: Option<NaiveDate>,
    pub parent_birth_dates: Vec<Option<NaiveDate>>,
}

fn validate_student_identity(
    req: &UpdateMyApplicationRequest,
) -> Result<Option<NaiveDate>, AppError> {
    check_max_len(req.full_name.as_deref(), 100, "Nama lengkap")?;
    check_max_len(req.nickname.as_deref(), 50, "Nama panggilan")?;
    check_max_len(req.birth_place.as_deref(), 100, "Tempat lahir")?;
    check_opt_pred(req.nik.as_deref(), is_valid_nik, "NIK harus 16 digit angka")?;
    check_opt_pred(
        req.nisn.as_deref(),
        is_valid_nisn,
        "NISN harus 10 digit angka",
    )?;
    check_opt_pred(
        req.phone.as_deref(),
        is_valid_mobile_phone,
        "No. HP harus berupa nomor seluler Indonesia yang valid",
    )?;
    check_range(req.child_order, 1, 30, "Anak ke")?;
    check_range(req.sibling_count, 0, 30, "Jumlah saudara")?;
    check_max_len(req.hobby.as_deref(), 100, "Hobi")?;
    check_max_len(req.aspiration.as_deref(), 100, "Cita-cita")?;
    req.birth_date
        .as_deref()
        .map(parse_flexible_date)
        .transpose()
}

fn validate_student_address_and_school(req: &UpdateMyApplicationRequest) -> Result<(), AppError> {
    check_max_len(req.street.as_deref(), 255, "Alamat jalan")?;
    check_opt_pred(
        req.rt.as_deref(),
        is_valid_rt_rw,
        "RT harus 1 sampai 3 digit",
    )?;
    check_opt_pred(
        req.rw.as_deref(),
        is_valid_rt_rw,
        "RW harus 1 sampai 3 digit",
    )?;
    check_opt_pred(
        req.postal_code.as_deref(),
        is_valid_postal_code,
        "Kode pos harus 5 digit",
    )?;
    for (code, msg) in [
        (req.province_code.as_deref(), "Kode provinsi tidak valid"),
        (
            req.regency_code.as_deref(),
            "Kode kabupaten/kota tidak valid",
        ),
        (req.district_code.as_deref(), "Kode kecamatan tidak valid"),
        (
            req.village_code.as_deref(),
            "Kode desa/kelurahan tidak valid",
        ),
    ] {
        check_opt_pred(code, is_valid_region_code, msg)?;
    }
    check_max_len(
        req.previous_school_name.as_deref(),
        200,
        "Nama sekolah asal",
    )?;
    check_opt_pred(
        req.previous_school_npsn.as_deref(),
        is_valid_npsn,
        "NPSN sekolah asal harus 8 digit",
    )?;
    check_max_len(
        req.previous_school_address.as_deref(),
        255,
        "Alamat sekolah asal",
    )?;
    check_range(req.graduation_year, 1990, 2100, "Tahun lulus")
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
