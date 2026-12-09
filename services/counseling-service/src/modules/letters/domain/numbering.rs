use chrono::{Datelike, NaiveDate};
use platform_core::error::AppError;

use crate::modules::letters::domain::types::LetterType;

pub(crate) struct LetterNumberParams<'a> {
    pub pattern: &'a str,
    pub sequence_number: i32,
    pub institution_code: &'a str,
    pub academic_year_code: &'a str,
    pub letter_type: LetterType,
    pub letter_date: NaiveDate,
}

pub(crate) fn roman_month(month: u32) -> Result<&'static str, AppError> {
    match month {
        1 => Ok("I"),
        2 => Ok("II"),
        3 => Ok("III"),
        4 => Ok("IV"),
        5 => Ok("V"),
        6 => Ok("VI"),
        7 => Ok("VII"),
        8 => Ok("VIII"),
        9 => Ok("IX"),
        10 => Ok("X"),
        11 => Ok("XI"),
        12 => Ok("XII"),
        _ => Err(AppError::bad_request("Bulan surat tidak valid")),
    }
}

pub(crate) fn format_letter_number(params: &LetterNumberParams<'_>) -> Result<String, AppError> {
    if params.sequence_number <= 0 {
        return Err(AppError::bad_request("Nomor urut surat harus positif"));
    }
    let seq = format!("{:03}", params.sequence_number);
    let roman = roman_month(params.letter_date.month())?;
    let year = params.letter_date.year().to_string();
    let code = params.letter_type.default_code();
    let formatted = params
        .pattern
        .replace("{seq}", &seq)
        .replace("{inst}", params.institution_code)
        .replace("{code}", code)
        .replace("{ay}", params.academic_year_code)
        .replace("{romanMonth}", roman)
        .replace("{year}", &year);
    Ok(formatted)
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn roman_month_maps_1_to_12_and_rejects_out_of_range() -> TestResult {
        let expected = [
            "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII",
        ];
        for (idx, exp) in expected.iter().enumerate() {
            let month = u32::try_from(idx + 1)?;
            assert_eq!(roman_month(month)?, *exp);
        }
        assert!(roman_month(0).is_err());
        assert!(roman_month(13).is_err());
        Ok(())
    }

    #[test]
    fn format_letter_number_supports_default_and_academic_year_patterns() -> TestResult {
        let date = NaiveDate::from_ymd_opt(2026, 8, 15).ok_or("bad date")?;
        let default_num = format_letter_number(&LetterNumberParams {
            pattern: "{seq}/{inst}/{code}/{romanMonth}/{year}",
            sequence_number: 1,
            institution_code: "MTs-241",
            academic_year_code: "26.27",
            letter_type: LetterType::ParentSummons,
            letter_date: date,
        })?;
        assert_eq!(default_num, "001/MTs-241/PO/VIII/2026");

        let ay_num = format_letter_number(&LetterNumberParams {
            pattern: "{seq}/{code}-{ay}/{inst}/{romanMonth}/{year}",
            sequence_number: 1,
            institution_code: "MTs-241",
            academic_year_code: "26.27",
            letter_type: LetterType::ParentSummons,
            letter_date: date,
        })?;
        assert_eq!(ay_num, "001/PO-26.27/MTs-241/VIII/2026");

        let large_seq = format_letter_number(&LetterNumberParams {
            pattern: "{seq}/{inst}/{code}/{romanMonth}/{year}",
            sequence_number: 1024,
            institution_code: "MTs-241",
            academic_year_code: "26.27",
            letter_type: LetterType::Dispensation,
            letter_date: NaiveDate::from_ymd_opt(2026, 12, 1).ok_or("bad date")?,
        })?;
        assert_eq!(large_seq, "1024/MTs-241/SDIS/XII/2026");
        Ok(())
    }
}
