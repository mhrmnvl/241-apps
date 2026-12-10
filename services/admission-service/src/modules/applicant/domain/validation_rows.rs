use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;

use super::dto_request::{
    UpdateApplicationAchievementRequest, UpdateApplicationParentRequest,
    UpdateApplicationScholarshipRequest,
};
use super::validation::{
    is_valid_mobile_phone, is_valid_nik, is_valid_postal_code, is_valid_region_code, is_valid_rt_rw,
};
use crate::shared::http_utils::parse_flexible_date;

pub fn check_max_len(val: Option<&str>, max: usize, label: &str) -> Result<(), AppError> {
    if let Some(s) = val
        && s.chars().count() > max
    {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max} karakter"
        )));
    }
    Ok(())
}

pub fn check_opt_pred(
    val: Option<&str>,
    pred: fn(&str) -> bool,
    msg: &str,
) -> Result<(), AppError> {
    if let Some(s) = val
        && !pred(s)
    {
        return Err(AppError::bad_request(msg));
    }
    Ok(())
}

pub fn check_range(val: Option<i32>, min: i32, max: i32, label: &str) -> Result<(), AppError> {
    if let Some(n) = val
        && !(min..=max).contains(&n)
    {
        return Err(AppError::bad_request(format!(
            "{label} harus antara {min} dan {max}"
        )));
    }
    Ok(())
}

pub fn check_patch_max_len(
    val: &PatchField<String>,
    max: usize,
    label: &str,
) -> Result<(), AppError> {
    check_max_len(val.value().map(String::as_str), max, label)
}

pub fn check_patch_pred(
    val: &PatchField<String>,
    pred: fn(&str) -> bool,
    msg: &str,
) -> Result<(), AppError> {
    check_opt_pred(val.value().map(String::as_str), pred, msg)
}

pub fn check_patch_range(
    val: &PatchField<i32>,
    min: i32,
    max: i32,
    label: &str,
) -> Result<(), AppError> {
    check_range(val.value().copied(), min, max, label)
}

pub fn validate_parent(
    row: &UpdateApplicationParentRequest,
) -> Result<Option<NaiveDate>, AppError> {
    check_max_len(Some(&row.name), 100, "Nama orang tua/wali")?;
    check_opt_pred(row.nik.as_deref(), is_valid_nik, "NIK wali harus 16 digit")?;
    check_max_len(
        row.birth_place.as_deref(),
        100,
        "Tempat lahir orang tua/wali",
    )?;
    check_opt_pred(
        row.phone.as_deref(),
        is_valid_mobile_phone,
        "No. HP orang tua/wali tidak valid",
    )?;
    check_max_len(row.street.as_deref(), 255, "Alamat orang tua/wali")?;
    check_opt_pred(
        row.rt.as_deref(),
        is_valid_rt_rw,
        "RT orang tua/wali harus 1-3 digit",
    )?;
    check_opt_pred(
        row.rw.as_deref(),
        is_valid_rt_rw,
        "RW orang tua/wali harus 1-3 digit",
    )?;
    check_opt_pred(
        row.postal_code.as_deref(),
        is_valid_postal_code,
        "Kode pos orang tua/wali harus 5 digit",
    )?;
    for code in [
        row.province_code.as_deref(),
        row.regency_code.as_deref(),
        row.district_code.as_deref(),
        row.village_code.as_deref(),
    ] {
        check_opt_pred(
            code,
            is_valid_region_code,
            "Kode wilayah orang tua/wali tidak valid",
        )?;
    }
    row.birth_date
        .as_deref()
        .map(parse_flexible_date)
        .transpose()
}

pub fn validate_achievement(row: &UpdateApplicationAchievementRequest) -> Result<(), AppError> {
    check_range(Some(row.year), 1990, 2100, "Tahun prestasi")?;
    if row.competition_name.trim().is_empty() {
        return Err(AppError::bad_request("Nama lomba wajib diisi"));
    }
    check_max_len(Some(&row.competition_name), 150, "Nama lomba")?;
    check_max_len(row.organizer.as_deref(), 150, "Penyelenggara")?;
    if row.rank.trim().is_empty() {
        return Err(AppError::bad_request("Peringkat lomba wajib diisi"));
    }
    check_max_len(Some(&row.rank), 50, "Peringkat lomba")
}

pub fn validate_scholarship(row: &UpdateApplicationScholarshipRequest) -> Result<(), AppError> {
    check_range(Some(row.year), 1990, 2100, "Tahun beasiswa")?;
    if row.scholarship_name.trim().is_empty() {
        return Err(AppError::bad_request("Nama beasiswa wajib diisi"));
    }
    check_max_len(Some(&row.scholarship_name), 150, "Nama beasiswa")?;
    if row.provider_name.trim().is_empty() {
        return Err(AppError::bad_request("Pemberi beasiswa wajib diisi"));
    }
    check_max_len(Some(&row.provider_name), 150, "Pemberi beasiswa")?;
    check_max_len(row.duration.as_deref(), 50, "Durasi beasiswa")?;
    check_max_len(row.kip_number.as_deref(), 30, "Nomor KIP")?;
    if row.amount.is_some_and(|a| a < 0) {
        return Err(AppError::bad_request(
            "Nominal beasiswa tidak boleh negatif",
        ));
    }
    Ok(())
}
