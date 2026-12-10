use platform_core::error::AppError;
use serde_json::Value;

pub fn assert_positive_rupiah(amount: i64, field: &str) -> Result<i64, AppError> {
    if amount <= 0 {
        return Err(AppError::bad_request(format!(
            "{field} harus lebih besar dari nol"
        )));
    }
    Ok(amount)
}

pub fn compute_percentage_half_up(amount: i64, pct: i64) -> i64 {
    if amount <= 0 || pct <= 0 {
        return 0;
    }
    let raw = (i128::from(amount) * i128::from(pct) + 50) / 100;
    let capped = raw.min(i128::from(amount));
    i64::try_from(capped).unwrap_or(amount)
}

pub fn ratio_percent_2dp(numerator: i64, denominator: i64) -> Option<f64> {
    if denominator <= 0 {
        return None;
    }
    let num = i128::from(numerator);
    let den = i128::from(denominator);
    let abs_scaled = (num.abs() * 20_000 + den) / (den * 2);
    let whole = abs_scaled / 100;
    let frac = abs_scaled % 100;
    let sign = if num < 0 && abs_scaled > 0 { "-" } else { "" };
    format!("{sign}{whole}.{frac:02}").parse::<f64>().ok()
}

pub fn parse_exact_rupiah_json(value: &Value) -> Result<i64, AppError> {
    match value {
        Value::Number(num) => parse_exact_rupiah_number(num),
        Value::String(raw) => parse_exact_rupiah_str(raw),
        _ => Err(invalid_rupiah()),
    }
}

fn parse_exact_rupiah_number(num: &serde_json::Number) -> Result<i64, AppError> {
    if let Some(i) = num.as_i64() {
        return if i < 0 { Err(invalid_rupiah()) } else { Ok(i) };
    }
    if let Some(u) = num.as_u64() {
        return i64::try_from(u).map_err(|_| invalid_rupiah());
    }
    parse_exact_rupiah_str(&num.to_string())
}

fn parse_exact_rupiah_str(raw: &str) -> Result<i64, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.starts_with('-') {
        return Err(invalid_rupiah());
    }
    let unsigned = trimmed.strip_prefix('+').unwrap_or(trimmed);
    let expanded = expand_scientific(unsigned)?;
    let mut parts = expanded.split('.');
    let whole = parts.next().ok_or_else(invalid_rupiah)?;
    let frac = parts.next();
    if parts.next().is_some() || whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid_rupiah());
    }
    if let Some(f) = frac
        && (f.is_empty() || !f.bytes().all(|b| b == b'0'))
    {
        return Err(invalid_rupiah());
    }
    whole.parse::<i64>().map_err(|_| invalid_rupiah())
}

fn expand_scientific(unsigned: &str) -> Result<String, AppError> {
    let Some((mantissa, exp_raw)) = unsigned.split_once(['e', 'E']) else {
        return Ok(unsigned.to_owned());
    };
    let exp: i32 = exp_raw.parse().map_err(|_| invalid_rupiah())?;
    let (int_part, frac_part) = match mantissa.split_once('.') {
        Some((i, f)) => (i, f),
        None => (mantissa, ""),
    };
    if int_part.is_empty()
        || !int_part.bytes().all(|b| b.is_ascii_digit())
        || !frac_part.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(invalid_rupiah());
    }
    let digits = format!("{int_part}{frac_part}");
    let int_len = i32::try_from(int_part.len()).map_err(|_| invalid_rupiah())?;
    let total_len = i32::try_from(digits.len()).map_err(|_| invalid_rupiah())?;
    let decimal_pos = int_len.checked_add(exp).ok_or_else(invalid_rupiah)?;
    if decimal_pos <= 0 {
        return if digits.bytes().all(|b| b == b'0') {
            Ok("0".to_owned())
        } else {
            Err(invalid_rupiah())
        };
    }
    if decimal_pos >= total_len {
        let zeros = usize::try_from(decimal_pos - total_len).map_err(|_| invalid_rupiah())?;
        if zeros > 20 {
            return Err(invalid_rupiah());
        }
        return Ok(format!("{digits}{}", "0".repeat(zeros)));
    }
    let split = usize::try_from(decimal_pos).map_err(|_| invalid_rupiah())?;
    Ok(format!("{}.{}", &digits[..split], &digits[split..]))
}

fn invalid_rupiah() -> AppError {
    AppError::bad_request("Nominal Rupiah harus berupa bilangan bulat non-negatif")
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::json;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn assert_positive_rupiah_accepts_positive_and_rejects_zero_or_negative() -> TestResult {
        assert_eq!(assert_positive_rupiah(150_000, "amount")?, 150_000);
        let zero_err = assert_positive_rupiah(0, "amount")
            .err()
            .ok_or("expected error for zero")?;
        assert_eq!(zero_err.status_code(), StatusCode::BAD_REQUEST);
        let neg_err = assert_positive_rupiah(-1, "amount")
            .err()
            .ok_or("expected error for negative")?;
        assert_eq!(neg_err.status_code(), StatusCode::BAD_REQUEST);
        Ok(())
    }

    #[test]
    fn compute_percentage_uses_half_up_rupiah_rounding() {
        assert_eq!(compute_percentage_half_up(150_001, 50), 75_001);
        assert_eq!(compute_percentage_half_up(150_001, 49), 73_500);
        assert_eq!(compute_percentage_half_up(150_001, 100), 150_001);
        assert_eq!(compute_percentage_half_up(150_001, 0), 0);
        assert_eq!(compute_percentage_half_up(1, 50), 1);
    }

    #[test]
    fn ratio_percent_2dp_computes_exact_rounded_ratio() {
        assert_eq!(ratio_percent_2dp(1, 3), Some(33.33));
        assert_eq!(ratio_percent_2dp(2, 3), Some(66.67));
        assert_eq!(ratio_percent_2dp(1, 2), Some(50.0));
        assert_eq!(ratio_percent_2dp(0, 100), Some(0.0));
        assert_eq!(ratio_percent_2dp(100, 0), None);
        assert_eq!(ratio_percent_2dp(100, -5), None);
    }

    #[test]
    fn parse_exact_rupiah_json_accepts_whole_numbers_and_rejects_fractions_or_negatives()
    -> TestResult {
        assert_eq!(parse_exact_rupiah_json(&json!(100_000))?, 100_000);
        assert_eq!(parse_exact_rupiah_json(&json!(0))?, 0);
        assert_eq!(parse_exact_rupiah_json(&json!(100_000.0))?, 100_000);
        assert_eq!(parse_exact_rupiah_json(&json!("100000"))?, 100_000);
        assert_eq!(parse_exact_rupiah_json(&json!("100000.00"))?, 100_000);
        assert!(parse_exact_rupiah_json(&json!(100_000.5)).is_err());
        assert!(parse_exact_rupiah_json(&json!("100000.50")).is_err());
        assert!(parse_exact_rupiah_json(&json!(-1)).is_err());
        assert!(parse_exact_rupiah_json(&json!("-1")).is_err());
        assert!(parse_exact_rupiah_json(&json!(-1.0)).is_err());
        assert!(parse_exact_rupiah_json(&json!(null)).is_err());
        assert!(parse_exact_rupiah_json(&json!("abc")).is_err());
        Ok(())
    }

    #[test]
    fn parse_exact_rupiah_json_handles_scientific_exponents_without_large_allocation() -> TestResult
    {
        assert_eq!(parse_exact_rupiah_json(&json!("1e5"))?, 100_000);
        assert_eq!(parse_exact_rupiah_json(&json!("0e-1000000000"))?, 0);
        assert!(parse_exact_rupiah_json(&json!("1e-1000000000")).is_err());
        assert!(parse_exact_rupiah_json(&json!("1e-2147483648")).is_err());
        Ok(())
    }
}
