use std::collections::HashMap;

use jiff::civil::Date;
use platform_core::error::AppError;
use uuid::Uuid;

use super::dto::{RegisterApplicantInput, UploadPaymentProofInput};
use super::dto_request::UpdateApplicationScholarshipRequest;
use crate::shared::http_utils::{parse_flexible_date, require_trimmed_non_empty};

const KIP_CATEGORY: &str = "KIP/PIP";

pub fn is_digits(raw: &str, min_len: usize, max_len: usize) -> bool {
    (min_len..=max_len).contains(&raw.len()) && raw.bytes().all(|b| b.is_ascii_digit())
}

pub fn is_valid_nik(raw: &str) -> bool {
    is_digits(raw, 16, 16)
}

pub fn is_valid_nisn(raw: &str) -> bool {
    is_digits(raw, 10, 10)
}

pub fn is_valid_mobile_phone(raw: &str) -> bool {
    let Some(rest) = raw.strip_prefix("+62").or_else(|| raw.strip_prefix('0')) else {
        return false;
    };
    rest.starts_with('8') && is_digits(rest, 9, 12)
}

pub fn is_valid_npsn(raw: &str) -> bool {
    is_digits(raw, 8, 8)
}

pub fn is_valid_postal_code(raw: &str) -> bool {
    is_digits(raw, 5, 5)
}

pub fn is_valid_rt_rw(raw: &str) -> bool {
    is_digits(raw, 1, 3)
}

pub fn is_valid_region_code(raw: &str) -> bool {
    if raw.is_empty() {
        return true;
    }
    let parts: Vec<&str> = raw.split('.').collect();
    match parts.as_slice() {
        [p] => is_digits(p, 2, 2),
        [p, r] => is_digits(p, 2, 2) && is_digits(r, 2, 2),
        [p, r, d] => is_digits(p, 2, 2) && is_digits(r, 2, 2) && is_digits(d, 2, 2),
        [p, r, d, v] => {
            is_digits(p, 2, 2) && is_digits(r, 2, 2) && is_digits(d, 2, 2) && is_digits(v, 4, 4)
        }
        _ => false,
    }
}

pub fn is_valid_email(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.chars().count() > 255
        || trimmed.chars().any(char::is_whitespace)
    {
        return false;
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && domain.split('.').all(|part| !part.is_empty())
}

pub fn settle_kip(
    scholarships: Vec<UpdateApplicationScholarshipRequest>,
    category_names: &HashMap<Uuid, String>,
) -> Result<Vec<UpdateApplicationScholarshipRequest>, AppError> {
    let mut out = Vec::with_capacity(scholarships.len());
    for mut row in scholarships {
        let is_kip = category_names.get(&row.category_id).map(String::as_str) == Some(KIP_CATEGORY);
        let trimmed_kip = row
            .kip_number
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        if is_kip && trimmed_kip.is_none() {
            return Err(AppError::bad_request(
                "No. KIP wajib diisi untuk beasiswa KIP/PIP",
            ));
        }
        row.kip_number = if is_kip { trimmed_kip } else { None };
        out.push(row);
    }
    Ok(out)
}

pub fn validate_register_input(input: &RegisterApplicantInput) -> Result<(), AppError> {
    let _ = require_trimmed_non_empty(
        &input.full_name,
        100,
        "Nama lengkap wajib diisi",
        "Nama lengkap maksimal 100 karakter",
    )?;
    if !is_valid_email(&input.email) {
        return Err(AppError::bad_request("Format email tidak valid"));
    }
    if let Some(phone) = input
        .phone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && phone.chars().count() > 15
    {
        return Err(AppError::bad_request("No. HP maksimal 15 karakter"));
    }
    platform_core::password_policy::check_password(&input.password, Some(input.email.trim()))?;
    if input.password_confirm.is_empty() || input.password != input.password_confirm {
        return Err(AppError::bad_request("Konfirmasi kata sandi tidak cocok"));
    }
    if input.admission_type.is_some() != input.target_grade_id.is_some() {
        return Err(AppError::bad_request(
            "Jenis pendaftaran dan tingkat kelas harus diisi bersama",
        ));
    }
    Ok(())
}

pub fn validate_payment_fields(
    input: &UploadPaymentProofInput,
    today: Date,
) -> Result<(String, String, Date), AppError> {
    let bank_name = require_trimmed_non_empty(
        &input.bank_name,
        100,
        "Nama bank wajib diisi",
        "Nama bank maksimal 100 karakter",
    )?;
    let sender = require_trimmed_non_empty(
        &input.sender_account_name,
        100,
        "Nama pengirim wajib diisi",
        "Nama pengirim maksimal 100 karakter",
    )?;
    let date = parse_flexible_date(&input.transfer_date)?;
    if date > today {
        return Err(AppError::bad_request(
            "Tanggal transfer tidak boleh melewati hari ini",
        ));
    }
    Ok((bank_name, sender, date))
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_nik_nisn_npsn_postal_rt_rw() {
        assert!(is_valid_nik("3205010101150001"));
        assert!(!is_valid_nik("32050101011500AB"));
        assert!(!is_valid_nik("1234"));
        assert!(is_valid_nisn("0123456789"));
        assert!(!is_valid_nisn("12345"));
        assert!(is_valid_npsn("20212345"));
        assert!(!is_valid_npsn("MI-12345"));
        assert!(is_valid_postal_code("44151"));
        assert!(!is_valid_postal_code("4415"));
        assert!(is_valid_rt_rw("1"));
        assert!(is_valid_rt_rw("012"));
        assert!(!is_valid_rt_rw("01/02"));
        assert!(!is_valid_rt_rw("1234"));
    }

    #[test]
    fn validates_mobile_phone_email_and_region_prefixes() {
        assert!(is_valid_mobile_phone("081234567890"));
        assert!(is_valid_mobile_phone("+6281234567890"));
        assert!(!is_valid_mobile_phone("0212345678"));
        assert!(!is_valid_mobile_phone("0812-3456"));
        assert!(is_valid_region_code(""));
        assert!(is_valid_region_code("32"));
        assert!(is_valid_region_code("32.04.10.2001"));
        assert!(!is_valid_region_code("32.04.10.201"));
        assert!(is_valid_email("ahmad@example.com"));
        assert!(!is_valid_email("not-an-email"));
    }

    fn mk_scholarship(
        category_id: Uuid,
        provider_type_id: Uuid,
        kip_number: Option<&str>,
    ) -> UpdateApplicationScholarshipRequest {
        UpdateApplicationScholarshipRequest {
            year: 2025,
            category_id,
            scholarship_name: "Beasiswa".to_owned(),
            provider_name: "Instansi".to_owned(),
            provider_type_id,
            duration: None,
            kip_number: kip_number.map(str::to_owned),
            amount: Some(450_000),
            file_id: None,
        }
    }

    #[test]
    fn settle_kip_requires_kip_number_for_kip_pip_and_clears_others() -> TestResult {
        let kip_cat = Uuid::new_v4();
        let other_cat = Uuid::new_v4();
        let prov = Uuid::new_v4();
        let mut names = HashMap::new();
        names.insert(kip_cat, "KIP/PIP".to_owned());
        names.insert(other_cat, "Prestasi".to_owned());

        assert!(settle_kip(vec![mk_scholarship(kip_cat, prov, Some("   "))], &names).is_err());

        let settled = settle_kip(
            vec![
                mk_scholarship(kip_cat, prov, Some(" KIP123 ")),
                mk_scholarship(other_cat, prov, Some("KIP999")),
            ],
            &names,
        )?;
        assert_eq!(settled[0].kip_number.as_deref(), Some("KIP123"));
        assert_eq!(settled[1].kip_number, None);
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn registration_password_uses_email_and_policy() {
    for password in ["password1234", "xxBudi@example.org", "abcdefghijk"] {
        let input = RegisterApplicantInput {
            email: "budi@example.org".to_owned(),
            full_name: "Sample".to_owned(),
            phone: None,
            password: password.to_owned(),
            password_confirm: password.to_owned(),
            wave_id: None,
            admission_type: None,
            target_grade_id: None,
        };
        assert!(
            matches!(validate_register_input(&input), Err(AppError::BadRequest {code: Some(code), ..}) if code.starts_with("PASSWORD_"))
        );
    }
}
