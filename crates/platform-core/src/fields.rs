use crate::error::AppError;
use crate::patch::PatchField;

const MAX_EMAIL_LEN: usize = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldError(&'static str);

impl FieldError {
    #[must_use]
    pub fn at(self, field: &str) -> AppError {
        AppError::bad_request(self.0).with("field", field)
    }
}

pub type Parser = fn(&str) -> Result<String, FieldError>;

pub fn parse_nik(raw: &str) -> Result<String, FieldError> {
    digits(raw, 16, "NIK_INVALID")
}

pub fn parse_nisn(raw: &str) -> Result<String, FieldError> {
    digits(raw, 10, "NISN_INVALID")
}

pub fn parse_npsn(raw: &str) -> Result<String, FieldError> {
    digits(raw, 8, "NPSN_INVALID")
}

pub fn parse_postal_code(raw: &str) -> Result<String, FieldError> {
    digits(raw, 5, "POSTAL_CODE_INVALID")
}

pub fn parse_phone(raw: &str) -> Result<String, FieldError> {
    let compact: String = raw
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    let local = compact
        .strip_prefix("+62")
        .or_else(|| compact.strip_prefix('0'))
        .filter(|rest| rest.starts_with('8') && (9..=12).contains(&rest.len()) && all_digits(rest))
        .ok_or(FieldError("PHONE_INVALID"))?;
    Ok(format!("0{local}"))
}

pub fn parse_email(raw: &str) -> Result<String, FieldError> {
    let email = raw.trim().to_lowercase();
    if email.len() <= MAX_EMAIL_LEN && is_email(&email) {
        Ok(email)
    } else {
        Err(FieldError("EMAIL_INVALID"))
    }
}

pub fn optional(raw: Option<&str>, parse: Parser) -> Result<Option<String>, FieldError> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(parse)
        .transpose()
}

pub fn parse_changed(raw: &str, stored: Option<&str>, parse: Parser) -> Result<String, FieldError> {
    let trimmed = raw.trim();
    if stored == Some(trimmed) {
        return Ok(trimmed.to_owned());
    }
    parse(trimmed)
}

pub fn parse_patch(
    field: PatchField<String>,
    stored: Option<&str>,
    parse: Parser,
) -> Result<PatchField<String>, FieldError> {
    match field.normalize() {
        PatchField::Set(raw) => parse_changed(&raw, stored, parse).map(PatchField::Set),
        unset => Ok(unset),
    }
}

fn digits(raw: &str, len: usize, code: &'static str) -> Result<String, FieldError> {
    let trimmed = raw.trim();
    if trimmed.len() == len && all_digits(trimmed) {
        Ok(trimmed.to_owned())
    } else {
        Err(FieldError(code))
    }
}

fn all_digits(value: &str) -> bool {
    value.bytes().all(|b| b.is_ascii_digit())
}

fn is_email(value: &str) -> bool {
    value
        .split_once('@')
        .is_some_and(|(local, domain)| is_local_part(local) && is_domain(domain))
}

fn is_local_part(local: &str) -> bool {
    !local.is_empty()
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_'+-.".contains(&b))
}

fn is_domain(domain: &str) -> bool {
    let labels: Vec<&str> = domain.split('.').collect();
    labels.len() >= 2
        && labels.iter().all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && labels
            .last()
            .is_some_and(|tld| tld.len() >= 2 && tld.bytes().all(|b| b.is_ascii_alphabetic()))
}
