use jiff::ToSpan;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use service_kit::error::AppError;

use super::models::PrayerMonthDto;
use super::prayer::{Place, prayer_day};

const MONTHS_LISTED: i32 = 12;

pub(crate) fn month_not_found() -> AppError {
    AppError::not_found("PRAYER_MONTH_NOT_FOUND")
}

pub(crate) fn listed_month(year: i16, month: i8, today: Date) -> Result<Date, AppError> {
    let years_ahead = i32::from(year) - i32::from(today.year());
    let months_ahead = years_ahead * 12 + i32::from(month) - i32::from(today.month());
    Date::new(year, month, 1)
        .ok()
        .filter(|_| (0..MONTHS_LISTED).contains(&months_ahead))
        .ok_or_else(month_not_found)
}

pub(crate) fn prayer_month(
    place: Place,
    first: Date,
    tz: &TimeZone,
) -> Result<PrayerMonthDto, AppError> {
    let days = first
        .series(1.day())
        .take_while(|day| day.month() == first.month())
        .map(|day| prayer_day(place, day, tz))
        .collect::<Result<_, _>>()?;
    Ok(PrayerMonthDto {
        month: first.strftime("%Y-%m").to_string(),
        days,
    })
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use service_kit::time::jakarta_tz;

    use super::super::{hijri_months, prayer_place};
    use super::*;

    const PLACE: Place = Place {
        latitude: -7.2,
        longitude: 107.9,
    };

    fn code_of(year: i16, month: i8, today: Date) -> Result<Date, String> {
        listed_month(year, month, today).map_err(|error| error.into_refusal().code)
    }

    #[test]
    fn lists_this_month_and_the_eleven_after_it() {
        let refused = Err("PRAYER_MONTH_NOT_FOUND".to_owned());

        for (today, first, last, before, after) in [
            (
                date(2026, 12, 31),
                (2026, 12),
                (2027, 11),
                (2026, 11),
                (2027, 12),
            ),
            (
                date(2027, 1, 1),
                (2027, 1),
                (2027, 12),
                (2026, 12),
                (2028, 1),
            ),
        ] {
            for (year, month) in [first, last] {
                assert_eq!(code_of(year, month, today), Ok(date(year, month, 1)));
            }
            for (year, month) in [before, after, (2027, 0), (2027, 13), (2026, 13)] {
                assert_eq!(code_of(year, month, today), refused, "{year}-{month}");
            }
        }
    }

    #[test]
    fn gives_every_day_the_times_that_the_day_itself_gives() -> Result<(), AppError> {
        let tz = jakarta_tz();
        let month = prayer_month(PLACE, date(2028, 2, 1), &tz)?;

        assert_eq!(month.month, "2028-02");
        assert_eq!(month.days.len(), 29);
        for day in &month.days {
            assert_eq!(prayer_place(PLACE, day.date, &tz)?.days.first(), Some(day));
        }
        Ok(())
    }

    #[test]
    fn hijri_months_cover_all_listed_days() -> Result<(), Box<dyn std::error::Error>> {
        for today in [
            date(2026, 12, 30),
            date(2027, 1, 1),
            date(2027, 2, 7),
            date(2027, 2, 8),
            date(2027, 3, 31),
            date(2027, 7, 1),
            date(2031, 8, 31),
        ] {
            let months = hijri_months(today)?;
            let first_day = today.first_of_month();
            let day_after_last = first_day.checked_add(MONTHS_LISTED.months())?;

            assert!(
                months
                    .first()
                    .is_some_and(|month| month.start_date <= first_day)
            );
            assert!(
                months
                    .last()
                    .is_some_and(|month| month.start_date >= day_after_last)
            );
        }
        Ok(())
    }
}
