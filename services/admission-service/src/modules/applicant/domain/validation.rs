use std::collections::HashMap;

use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::fields::{optional, parse_email, parse_phone};
use uuid::Uuid;

use super::dto::{RegisterApplicantInput, UploadPaymentProofInput};
use super::dto_request::UpdateApplicationScholarshipRequest;
use crate::shared::http_utils::{require_date, require_trimmed_non_empty};

const KIP_CATEGORY: &str = "KIP/PIP";

fn is_digits(raw: &str, min_len: usize, max_len: usize) -> bool {
    (min_len..=max_len).contains(&raw.len()) && raw.bytes().all(|b| b.is_ascii_digit())
}

pub(crate) fn is_valid_rt_rw(raw: &str) -> bool {
    is_digits(raw, 1, 3)
}

pub(crate) fn is_valid_region_code(raw: &str) -> bool {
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

pub(crate) fn settle_kip(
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
            return Err(AppError::bad_request("KIP_NUMBER_REQUIRED"));
        }
        row.kip_number = if is_kip { trimmed_kip } else { None };
        out.push(row);
    }
    Ok(out)
}

#[derive(Debug)]
pub(crate) struct RegisterContact {
    pub username: String,
    pub phone: Option<String>,
}

pub(crate) fn validate_register_input(
    input: &RegisterApplicantInput,
) -> Result<RegisterContact, AppError> {
    let _ = require_trimmed_non_empty(&input.full_name, 100, "fullName")?;
    let username = parse_email(&input.email).map_err(|e| e.at("email"))?;
    let phone = optional(input.phone.as_deref(), parse_phone).map_err(|e| e.at("phone"))?;
    platform_core::password_policy::check_password(&input.password, Some(input.email.trim()))?;
    if input.password_confirm.is_empty() || input.password != input.password_confirm {
        return Err(AppError::bad_request("PASSWORD_CONFIRMATION_MISMATCH"));
    }
    if input.admission_type.is_some() != input.target_grade_id.is_some() {
        return Err(AppError::bad_request("ADMISSION_TYPE_AND_GRADE_REQUIRED"));
    }
    Ok(RegisterContact { username, phone })
}

pub(crate) fn validate_payment_fields(
    input: &UploadPaymentProofInput,
    today: Date,
) -> Result<(String, String, Date), AppError> {
    let bank_name = require_trimmed_non_empty(&input.bank_name, 100, "bankName")?;
    let sender = require_trimmed_non_empty(&input.sender_account_name, 100, "senderName")?;
    let date = require_date(&input.transfer_date)?;
    if date > today {
        return Err(AppError::bad_request("TRANSFER_DATE_IN_FUTURE"));
    }
    Ok((bank_name, sender, date))
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_rt_rw_and_region_prefixes() {
        assert!(is_valid_rt_rw("1"));
        assert!(is_valid_rt_rw("012"));
        assert!(!is_valid_rt_rw("01/02"));
        assert!(!is_valid_rt_rw("1234"));
        assert!(is_valid_region_code(""));
        assert!(is_valid_region_code("32"));
        assert!(is_valid_region_code("32.04.10.2001"));
        assert!(!is_valid_region_code("32.04.10.201"));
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
            matches!(validate_register_input(&input), Err(AppError::BadRequest(refusal)) if refusal.code.starts_with("PASSWORD_"))
        );
    }
}
