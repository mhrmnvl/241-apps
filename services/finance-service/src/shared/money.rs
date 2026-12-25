use platform_core::error::AppError;

pub(crate) fn assert_positive_rupiah(amount: i64, field: &str) -> Result<i64, AppError> {
    if amount <= 0 {
        return Err(AppError::bad_request("FIELD_NOT_POSITIVE").with("field", field));
    }
    Ok(amount)
}

pub(crate) fn compute_percentage_half_up(amount: i64, pct: i64) -> i64 {
    if amount <= 0 || pct <= 0 {
        return 0;
    }
    let raw = (i128::from(amount) * i128::from(pct) + 50) / 100;
    let capped = raw.min(i128::from(amount));
    i64::try_from(capped).unwrap_or(amount)
}

pub(crate) fn ratio_percent_2dp(numerator: i64, denominator: i64) -> Option<f64> {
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

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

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
}
