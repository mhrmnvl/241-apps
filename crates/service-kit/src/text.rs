use std::cmp::Ordering;
use std::fmt::Write;

use crate::error::AppError;
use crate::patch::PatchField;

fn check_length(text: &str, field: &str, max: usize) -> Result<(), AppError> {
    if text.chars().count() > max {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", field)
            .with("max", max));
    }
    Ok(())
}

pub fn optional_text(
    raw: Option<String>,
    field: &str,
    max: usize,
) -> Result<Option<String>, AppError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    check_length(text, field, max)?;
    Ok(Some(text.to_owned()))
}

pub fn patch_text(
    patch: PatchField<String>,
    field: &str,
    max: usize,
) -> Result<PatchField<String>, AppError> {
    let patch = patch.normalize();
    if let PatchField::Set(text) = &patch {
        check_length(text, field, max)?;
    }
    Ok(patch)
}

pub fn uri_encode(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

const ROMAN_NUMERALS: [&str; 12] = [
    "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII",
];

pub fn grade_level(name: &str) -> Option<u32> {
    let roman = name
        .split(|letter: char| !letter.is_ascii_alphanumeric())
        .find_map(|word| {
            ROMAN_NUMERALS
                .iter()
                .position(|numeral| numeral.eq_ignore_ascii_case(word))
        });
    if let Some(index) = roman {
        return u32::try_from(index + 1).ok();
    }
    let digits = name.trim_start_matches(|letter: char| !letter.is_ascii_digit());
    let end = digits
        .find(|letter: char| !letter.is_ascii_digit())
        .unwrap_or(digits.len());
    digits[..end].parse().ok()
}

pub fn class_cmp(left: &str, right: &str) -> Ordering {
    let level = |name| grade_level(name).unwrap_or(u32::MAX);
    level(left)
        .cmp(&level(right))
        .then_with(|| natural_cmp(left, right))
}

pub fn natural_cmp(left: &str, right: &str) -> Ordering {
    let mut a = left.as_bytes();
    let mut b = right.as_bytes();
    while !a.is_empty() && !b.is_empty() {
        if a[0].is_ascii_digit() && b[0].is_ascii_digit() {
            let (a_num, a_rest) = take_digits(a);
            let (b_num, b_rest) = take_digits(b);
            let ord = cmp_numeric_slice(a_num, b_num);
            if ord != Ordering::Equal {
                return ord;
            }
            a = a_rest;
            b = b_rest;
        } else {
            let ord = a[0].to_ascii_lowercase().cmp(&b[0].to_ascii_lowercase());
            if ord != Ordering::Equal {
                return ord;
            }
            a = &a[1..];
            b = &b[1..];
        }
    }
    a.len().cmp(&b.len()).then_with(|| left.cmp(right))
}

fn take_digits(bytes: &[u8]) -> (&[u8], &[u8]) {
    let end = bytes
        .iter()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(bytes.len());
    bytes.split_at(end)
}

fn cmp_numeric_slice(left: &[u8], right: &[u8]) -> Ordering {
    let a = strip_leading_zeros(left);
    let b = strip_leading_zeros(right);
    a.len()
        .cmp(&b.len())
        .then_with(|| a.cmp(b))
        .then_with(|| left.len().cmp(&right.len()))
}

fn strip_leading_zeros(digits: &[u8]) -> &[u8] {
    let first_non_zero = digits
        .iter()
        .position(|byte| *byte != b'0')
        .unwrap_or(digits.len());
    &digits[first_non_zero..]
}
