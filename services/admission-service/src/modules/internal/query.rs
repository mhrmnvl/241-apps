use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use uuid::Uuid;

use super::domain::{
    DEFAULT_INTERNAL_PAYMENTS_LIMIT, InternalApplicationsFilter, InternalPaymentsFilter,
    MAX_INTERNAL_LIMIT,
};
use crate::shared::enums::{AdmissionPaymentStatus, AdmissionStatus};

fn hex_byte(pair: &[u8]) -> Result<u8, AppError> {
    let hex = std::str::from_utf8(pair).map_err(|_| AppError::bad_request("INVALID_REQUEST"))?;
    u8::from_str_radix(hex, 16).map_err(|_| AppError::bad_request("INVALID_REQUEST"))
}

fn decode_query_component(raw: &str) -> Result<String, AppError> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut idx = 0;
    while idx < bytes.len() {
        match bytes[idx] {
            b'+' => {
                out.push(b' ');
                idx += 1;
            }
            b'%' if idx + 2 < bytes.len() => {
                out.push(hex_byte(&bytes[idx + 1..idx + 3])?);
                idx += 3;
            }
            b'%' => return Err(AppError::bad_request("INVALID_REQUEST")),
            byte => {
                out.push(byte);
                idx += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| AppError::bad_request("INVALID_REQUEST"))
}

fn parse_number(raw: &str, field: &str) -> Result<Option<i64>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    trimmed
        .parse()
        .map(Some)
        .map_err(|_| AppError::bad_request("INVALID_REQUEST").with("field", field))
}

fn parse_limit_value(raw: &str) -> Result<Option<i64>, AppError> {
    let Some(parsed) = parse_number(raw, "limit")? else {
        return Ok(None);
    };
    if !(1..=MAX_INTERNAL_LIMIT).contains(&parsed) {
        return Err(AppError::bad_request("INVALID_REQUEST")
            .with("field", "limit")
            .with("max", MAX_INTERNAL_LIMIT));
    }
    Ok(Some(parsed))
}

fn parse_optional_status(raw: &str) -> Result<Option<AdmissionStatus>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    trimmed
        .parse::<AdmissionStatus>()
        .map(Some)
        .map_err(|_| AppError::bad_request("INVALID_REQUEST").with("field", "status"))
}

fn parse_optional_wave_id(raw: &str) -> Result<Option<Uuid>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    Uuid::parse_str(trimmed)
        .map(Some)
        .map_err(|_| AppError::bad_request("INVALID_REQUEST").with("field", "waveId"))
}

fn parse_statuses_segment(
    raw: &str,
    out: &mut Vec<AdmissionPaymentStatus>,
) -> Result<(), AppError> {
    for part in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let status = part
            .parse::<AdmissionPaymentStatus>()
            .map_err(|_| AppError::bad_request("INVALID_REQUEST").with("field", "statuses"))?;
        if !out.contains(&status) {
            out.push(status);
        }
    }
    Ok(())
}

pub(crate) fn parse_internal_applications_query(
    raw: Option<&str>,
) -> Result<InternalApplicationsFilter, AppError> {
    let mut filter = InternalApplicationsFilter {
        search: None,
        status: None,
        wave_id: None,
        page: PaginationParams {
            page: None,
            limit: None,
        },
    };
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return Ok(filter);
    };
    let mut seen = HashSet::new();
    for pair in raw.split('&').filter(|s| !s.is_empty()) {
        let (raw_key, raw_val) = pair.split_once('=').unwrap_or((pair, ""));
        let key = decode_query_component(raw_key)?;
        if !seen.insert(key.clone()) {
            return Err(AppError::bad_request("INVALID_REQUEST").with("field", &key));
        }
        let val = decode_query_component(raw_val)?;
        apply_applications_param(&mut filter, &key, &val)?;
    }
    Ok(filter)
}

fn apply_applications_param(
    filter: &mut InternalApplicationsFilter,
    key: &str,
    val: &str,
) -> Result<(), AppError> {
    match key {
        "search" => {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                filter.search = Some(trimmed.to_owned());
            }
        }
        "status" => filter.status = parse_optional_status(val)?,
        "waveId" => filter.wave_id = parse_optional_wave_id(val)?,
        "page" => filter.page.page = parse_number(val, "page")?,
        "limit" => filter.page.limit = parse_number(val, "limit")?,
        _ => {
            return Err(AppError::bad_request("INVALID_REQUEST").with("field", key));
        }
    }
    Ok(())
}

pub(crate) fn parse_internal_payments_query(
    raw: Option<&str>,
) -> Result<InternalPaymentsFilter, AppError> {
    let mut filter = InternalPaymentsFilter {
        statuses: Vec::new(),
        limit: DEFAULT_INTERNAL_PAYMENTS_LIMIT,
    };
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return Ok(filter);
    };
    let mut seen_limit = false;
    for pair in raw.split('&').filter(|s| !s.is_empty()) {
        let (raw_key, raw_val) = pair.split_once('=').unwrap_or((pair, ""));
        let key = decode_query_component(raw_key)?;
        let val = decode_query_component(raw_val)?;
        match key.as_str() {
            "statuses" => parse_statuses_segment(&val, &mut filter.statuses)?,
            "limit" if !seen_limit => {
                seen_limit = true;
                if let Some(limit) = parse_limit_value(&val)? {
                    filter.limit = limit;
                }
            }
            _ => {
                return Err(AppError::bad_request("INVALID_REQUEST").with("field", &key));
            }
        }
    }
    Ok(filter)
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn parses_applications_query_defaults_and_rejects_invalid() -> TestResult {
        let def = parse_internal_applications_query(Some("search=&status=&waveId=&limit="))?;
        assert_eq!(def.page.limit, None);
        assert_eq!(def.search, None);
        assert_eq!(def.status, None);
        assert_eq!(def.wave_id, None);

        let wid = Uuid::new_v4();
        let raw = format!("search=Budi+Santoso&status=ACCEPTED&waveId={wid}&page=3&limit=100");
        let parsed = parse_internal_applications_query(Some(&raw))?;
        assert_eq!(parsed.search.as_deref(), Some("Budi Santoso"));
        assert_eq!(parsed.status, Some(AdmissionStatus::Accepted));
        assert_eq!(parsed.wave_id, Some(wid));
        assert_eq!((parsed.page.page, parsed.page.limit), (Some(3), Some(100)));

        for bad in [
            "status=BOGUS",
            "waveId=nope",
            "limit=abc",
            "limit[]=10",
            "limit=10&limit=20",
        ] {
            assert!(
                parse_internal_applications_query(Some(bad)).is_err(),
                "{bad}"
            );
        }
        Ok(())
    }

    #[test]
    fn parses_payments_query_comma_repeated_and_whitespace() -> TestResult {
        let comma = parse_internal_payments_query(Some("statuses=VERIFIED,%20PENDING&limit=100"))?;
        assert_eq!(
            comma.statuses,
            vec![
                AdmissionPaymentStatus::Verified,
                AdmissionPaymentStatus::Pending
            ]
        );
        assert_eq!(comma.limit, 100);

        let repeated =
            parse_internal_payments_query(Some("statuses=VERIFIED&statuses=REJECTED,VERIFIED"))?;
        assert_eq!(
            repeated.statuses,
            vec![
                AdmissionPaymentStatus::Verified,
                AdmissionPaymentStatus::Rejected
            ]
        );
        assert_eq!(repeated.limit, 200);

        let ws = parse_internal_payments_query(Some("statuses=%20%20&limit=%20"))?;
        assert_eq!(ws.statuses, Vec::<AdmissionPaymentStatus>::new());
        assert_eq!(ws.limit, 200);

        for bad in [
            "statuses=VERIFIED,BOGUS",
            "limit=0",
            "limit=1001",
            "limit[]=10",
            "limit=10&limit=20",
        ] {
            assert!(parse_internal_payments_query(Some(bad)).is_err(), "{bad}");
        }
        Ok(())
    }
}
