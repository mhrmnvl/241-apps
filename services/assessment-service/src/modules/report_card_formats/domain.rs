use jiff::civil::Date;
use serde::Deserialize;
use service_kit::error::AppError;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::report_card_types::{ReportCardFormatSettingsDto, ReportCardPrintPart};
use crate::shared::types::PredicateWord;

const MAX_PRINT_PLACE_LEN: usize = 100;
const MAX_WORD_LEN: usize = 60;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveReportCardFormatSettingsRequest {
    #[serde(default)]
    pub print_place: Option<String>,
    #[serde(default)]
    #[schema(format = Date)]
    pub print_date: Option<String>,
    pub conduct_scale: Vec<PredicateWord>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardFormatQuery {
    pub part: Option<ReportCardPrintPart>,
    pub semester_id: Option<Uuid>,
}

fn complete_words(mut words: Vec<PredicateWord>) -> Option<Vec<PredicateWord>> {
    for word in &mut words {
        word.label = word.label.trim().to_owned();
    }
    words.sort_by_key(|word| word.letter.as_str());
    let every_letter_once = words
        .iter()
        .map(|word| word.letter.as_str())
        .eq(["A", "B", "C", "D"]);
    let every_label_fits = words
        .iter()
        .all(|word| (1..=MAX_WORD_LEN).contains(&word.label.chars().count()));
    (every_letter_once && every_label_fits).then_some(words)
}

fn validate_print_date(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(date) = raw else {
        return Ok(None);
    };
    if date.len() != 10 || date.parse::<Date>().is_err() {
        return Err(AppError::bad_request("INVALID_DATE"));
    }
    Ok(Some(date))
}

pub(crate) fn validate_settings_request(
    req: SaveReportCardFormatSettingsRequest,
) -> Result<ReportCardFormatSettingsDto, AppError> {
    let print_place = match req.print_place {
        Some(raw) => {
            if raw.chars().count() > MAX_PRINT_PLACE_LEN {
                return Err(AppError::bad_request("FIELD_TOO_LONG")
                    .with("field", "printPlace")
                    .with("max", 100));
            }
            let trimmed = raw.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        }
        None => None,
    };
    let print_date = validate_print_date(req.print_date)?;
    let conduct_scale = complete_words(req.conduct_scale)
        .ok_or_else(|| AppError::bad_request("INVALID_PREDICATE_SCALE"))?;
    Ok(ReportCardFormatSettingsDto {
        print_place,
        print_date,
        conduct_scale,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::conduct_words::default_conduct_words;

    #[test]
    fn settings_validation_rejects_bad_date_and_trims_place() {
        let req = SaveReportCardFormatSettingsRequest {
            print_place: Some("  Bandung  ".to_owned()),
            print_date: Some("2026-12-20".to_owned()),
            conduct_scale: default_conduct_words(),
        };
        let valid = validate_settings_request(req);
        assert!(valid.is_ok());
        assert_eq!(
            valid.ok().and_then(|s| s.print_place).as_deref(),
            Some("Bandung")
        );
        let bad = SaveReportCardFormatSettingsRequest {
            print_place: None,
            print_date: Some("2026-02-30".to_owned()),
            conduct_scale: default_conduct_words(),
        };
        assert!(validate_settings_request(bad).is_err());
    }
}
