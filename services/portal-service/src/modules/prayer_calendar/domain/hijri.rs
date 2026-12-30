use jiff::ToSpan;
use jiff::civil::{Date, date};
use persis_times::CalendarService;
use service_kit::error::AppError;

use super::models::HijriMonthDto;
use super::unavailable;

const MONTHS_BACK: usize = 6;
const MONTHS_LISTED: usize = 25;
const COMPUTED_FROM: i32 = -7;
const COMPUTED_TO: i32 = 19;

const KNOWN_MONTH: i32 = 1448 * 12 + 8;
const KNOWN_START: Date = date(2027, 2, 8);
const KNOWN_START_JULIAN_DAY: f64 = 2_461_445.0;
const FARTHEST_DAYS: f64 = 1_000_000.0;
const MONTHS_PER_CYCLE: i32 = 360;
const DAYS_PER_CYCLE: i32 = 10_631;

pub(crate) fn hijri_months(today: Date) -> Result<Vec<HijriMonthDto>, AppError> {
    let days = (today - KNOWN_START).get_days();
    let near = KNOWN_MONTH + (days * MONTHS_PER_CYCLE).div_euclid(DAYS_PER_CYCLE);
    let mut calendar = CalendarService::default();
    let months = (near + COMPUTED_FROM..=near + COMPUTED_TO)
        .map(|index| month_at(&mut calendar, index))
        .collect::<Result<Vec<_>, _>>()?;
    let is_regular = months.windows(2).all(|pair| {
        matches!(pair, [month, next]
            if matches!((next.start_date - month.start_date).get_days(), 29 | 30))
    });
    if !is_regular {
        return Err(unavailable());
    }
    let current = months
        .iter()
        .rposition(|month| month.start_date <= today)
        .ok_or_else(unavailable)?;
    current
        .checked_sub(MONTHS_BACK)
        .and_then(|from| months.get(from..from + MONTHS_LISTED))
        .map(<[HijriMonthDto]>::to_vec)
        .ok_or_else(unavailable)
}

fn month_at(calendar: &mut CalendarService, index: i32) -> Result<HijriMonthDto, AppError> {
    let month = index.rem_euclid(12) + 1;
    let year = index.div_euclid(12);
    Ok(HijriMonthDto {
        start_date: date_of(calendar.abq_mabims(month, year)).ok_or_else(unavailable)?,
        month,
        year,
    })
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the distance is whole and at most a million days"
)]
fn date_of(julian_day: f64) -> Option<Date> {
    let days = julian_day - KNOWN_START_JULIAN_DAY;
    let is_whole = days.fract().abs() < f64::EPSILON;
    if !is_whole || days.abs() > FARTHEST_DAYS {
        return None;
    }
    KNOWN_START.checked_add((days as i64).days()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn start_of(months: &[HijriMonthDto], month: i32, year: i32) -> Option<Date> {
        months
            .iter()
            .find(|entry| (entry.month, entry.year) == (month, year))
            .map(|entry| entry.start_date)
    }

    #[test]
    fn follows_persis_from_six_months_back_to_eighteen_ahead() -> TestResult {
        let months = hijri_months(date(2026, 12, 30))?;

        assert_eq!(months.len(), 25);
        assert_eq!(
            months.first().map(|entry| (entry.month, entry.year)),
            Some((1, 1448))
        );
        assert_eq!(
            months.last().map(|entry| (entry.month, entry.year)),
            Some((1, 1450))
        );
        assert_eq!(start_of(&months, 7, 1448), Some(date(2026, 12, 10)));
        assert_eq!(start_of(&months, 9, 1448), Some(date(2027, 2, 8)));
        assert_eq!(start_of(&months, 10, 1448), Some(date(2027, 3, 10)));
        Ok(())
    }

    #[test]
    fn starts_the_new_month_on_its_first_day() -> TestResult {
        let before = hijri_months(date(2027, 2, 7))?;
        let on = hijri_months(date(2027, 2, 8))?;

        assert_eq!(before.get(6).map(|entry| entry.month), Some(8));
        assert_eq!(on.get(6).map(|entry| entry.month), Some(9));
        Ok(())
    }

    #[test]
    fn refuses_a_day_that_is_not_whole_or_not_a_number() {
        assert_eq!(date_of(2_461_445.0), Some(KNOWN_START));
        assert_eq!(date_of(2_461_445.5), None);
        assert_eq!(date_of(f64::NAN), None);
        assert_eq!(date_of(f64::INFINITY), None);
    }
}
