use chrono::NaiveDate;
use platform_core::error::AppError;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::rapor_types::{RaporFormatSettingsDto, RaporPrintPart};
use crate::shared::types::ScaleBand;

const MAX_PRINT_PLACE_LEN: usize = 100;
const MAX_SCALE_BANDS: usize = 12;
const MAX_BAND_LABEL_LEN: usize = 60;
const SCALE_INVALID_MSG: &str =
    "A scale must start at 0 and list bands from the highest minimum score down";

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveRaporFormatSettingsRequest {
    #[serde(default)]
    pub print_place: Option<String>,
    #[serde(default)]
    pub print_date: Option<String>,
    pub conduct_scale: Vec<ScaleBand>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RaporFormatQuery {
    pub part: Option<RaporPrintPart>,
    pub semester_id: Option<Uuid>,
}

pub(crate) fn is_valid_scale(bands: &[ScaleBand]) -> bool {
    if bands.is_empty() || bands.len() > MAX_SCALE_BANDS {
        return false;
    }
    let valid_items = bands.iter().all(|band| {
        band.min_score.is_finite()
            && (0.0..=100.0).contains(&band.min_score)
            && !band.label.trim().is_empty()
            && band.label.chars().count() <= MAX_BAND_LABEL_LEN
    });
    if !valid_items {
        return false;
    }
    let descending = bands
        .windows(2)
        .all(|pair| pair[0].min_score > pair[1].min_score);
    let ends_at_zero = bands
        .last()
        .is_some_and(|last| (last.min_score - 0.0).abs() == 0.0);
    descending && ends_at_zero
}

fn validate_print_date(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(date) = raw else {
        return Ok(None);
    };
    if date.len() != 10 || NaiveDate::parse_from_str(&date, "%Y-%m-%d").is_err() {
        return Err(AppError::bad_request(
            "printDate must be a valid YYYY-MM-DD date",
        ));
    }
    Ok(Some(date))
}

pub(crate) fn validate_settings_request(
    req: SaveRaporFormatSettingsRequest,
) -> Result<RaporFormatSettingsDto, AppError> {
    let print_place = match req.print_place {
        Some(raw) => {
            if raw.chars().count() > MAX_PRINT_PLACE_LEN {
                return Err(AppError::bad_request(
                    "printPlace must be at most 100 characters",
                ));
            }
            let trimmed = raw.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        }
        None => None,
    };
    let print_date = validate_print_date(req.print_date)?;
    if !is_valid_scale(&req.conduct_scale) {
        return Err(AppError::bad_request(SCALE_INVALID_MSG));
    }
    let conduct_scale = req
        .conduct_scale
        .into_iter()
        .map(|band| ScaleBand {
            min_score: band.min_score,
            letter: band.letter,
            label: band.label.trim().to_owned(),
        })
        .collect();
    Ok(RaporFormatSettingsDto {
        print_place,
        print_date,
        conduct_scale,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::types::PredicateLetter;

    fn band(min_score: f64, letter: PredicateLetter, label: &str) -> ScaleBand {
        ScaleBand {
            min_score,
            letter,
            label: label.to_owned(),
        }
    }

    #[test]
    fn scale_validation_requires_descending_unique_ending_at_zero() {
        let ok = vec![
            band(90.0, PredicateLetter::A, "Sangat Baik"),
            band(0.0, PredicateLetter::D, "Kurang"),
        ];
        assert!(is_valid_scale(&ok));
        assert!(!is_valid_scale(&[band(10.0, PredicateLetter::D, "Kurang")]));
        assert!(!is_valid_scale(&[
            band(80.0, PredicateLetter::B, "Baik"),
            band(80.0, PredicateLetter::C, "Cukup"),
            band(0.0, PredicateLetter::D, "Kurang"),
        ]));
        assert!(!is_valid_scale(&[]));
    }

    #[test]
    fn settings_validation_rejects_bad_date_and_trims_place() {
        let req = SaveRaporFormatSettingsRequest {
            print_place: Some("  Bandung  ".to_owned()),
            print_date: Some("2026-12-20".to_owned()),
            conduct_scale: vec![band(0.0, PredicateLetter::D, "Kurang")],
        };
        let valid = validate_settings_request(req);
        assert!(valid.is_ok());
        assert_eq!(
            valid.ok().and_then(|s| s.print_place).as_deref(),
            Some("Bandung")
        );
        let bad = SaveRaporFormatSettingsRequest {
            print_place: None,
            print_date: Some("2026-02-30".to_owned()),
            conduct_scale: vec![band(0.0, PredicateLetter::D, "Kurang")],
        };
        assert!(validate_settings_request(bad).is_err());
    }
}
