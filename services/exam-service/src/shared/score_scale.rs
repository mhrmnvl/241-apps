pub(crate) fn scale_score(raw_score: f64, max_score: f64) -> f64 {
    if max_score > 0.0 {
        (((raw_score / max_score) * 1e10).round() / 1e6 + 0.5).floor() / 100.0
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_scores_with_two_decimal_rounding_and_zero_guard() {
        assert!((scale_score(85.0, 100.0) - 85.0).abs() < f64::EPSILON);
        assert!((scale_score(2.0, 3.0) - 66.67).abs() < f64::EPSILON);
        assert!((scale_score(1.0, 3.0) - 33.33).abs() < f64::EPSILON);
        assert!((scale_score(10.0, 0.0) - 0.0).abs() < f64::EPSILON);
        assert!((scale_score(10.0, -5.0) - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn scaled_scores_equal_the_exact_fraction() {
        for max_score in [8_u32, 25, 30, 32, 40, 45, 60, 80, 100, 200] {
            for hundredths in 0..=max_score * 100 {
                let exact = (hundredths * 200 + max_score) / (max_score * 2);
                let scaled = scale_score(f64::from(hundredths) / 100.0, f64::from(max_score));
                assert!(
                    (scaled - f64::from(exact) / 100.0).abs() < 1e-9,
                    "{hundredths} hundredths of {max_score} gave {scaled}"
                );
            }
        }
    }
}
