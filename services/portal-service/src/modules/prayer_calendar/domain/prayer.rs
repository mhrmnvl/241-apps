use jiff::civil::Date;
use jiff::tz::TimeZone;
use persis_times::{ArahKiblat, Ihtiyath, PrayerMethod, SalatService, SalatValue};
use service_kit::error::AppError;

use super::models::{PrayerDayDto, PrayerPlaceDto};
use super::{day_after, unavailable};

const SAFETY_MINUTES: Ihtiyath = Ihtiyath {
    subuh: 2,
    syuruk: -2,
    zuhur: 2,
    asar: 2,
    magrib: 2,
    isya: 2,
};
const HEIGHT_ABOVE_SEA_METERS: f64 = 670.0;

const MINUTES_PER_HOUR: f64 = 60.0;
const SECONDS_PER_HOUR: f64 = 3_600.0;
const MINUTES_PER_DAY: f64 = 1_440.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Place {
    pub latitude: f64,
    pub longitude: f64,
}

pub(crate) fn prayer_place(
    place: Place,
    today: Date,
    tz: &TimeZone,
) -> Result<PrayerPlaceDto, AppError> {
    let qibla_bearing =
        ArahKiblat::default().arah_qiblat_spherical(place.longitude, place.latitude);
    if !qibla_bearing.is_finite() {
        return Err(unavailable());
    }
    Ok(PrayerPlaceDto {
        qibla_bearing,
        days: vec![
            prayer_day(place, today, tz)?,
            prayer_day(place, day_after(today)?, tz)?,
        ],
    })
}

pub(super) fn prayer_day(place: Place, day: Date, tz: &TimeZone) -> Result<PrayerDayDto, AppError> {
    let is_on_earth = place.latitude.abs() <= 90.0 && place.longitude.abs() <= 180.0;
    if !is_on_earth {
        return Err(unavailable());
    }
    let noon = day
        .at(12, 0, 0, 0)
        .to_zoned_datetime(tz.clone())
        .map_err(|_| unavailable())?;
    let times = SalatService.waktu_salat_harian_ihtiyath(
        day.day().into(),
        day.month().into(),
        day.year().into(),
        place.longitude,
        place.latitude,
        HEIGHT_ABOVE_SEA_METERS,
        f64::from(noon.offset().seconds()) / SECONDS_PER_HOUR,
        &PrayerMethod::PERSATUAN_ISLAM,
        SAFETY_MINUTES,
        None,
    );
    Ok(PrayerDayDto {
        date: day,
        fajr: clock(times.subuh)?,
        sunrise: clock(times.syuruk)?,
        dhuhr: clock(times.zuhur)?,
        asr: clock(times.asar)?,
        maghrib: clock(times.magrib)?,
        isha: clock(times.isya)?,
    })
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the minute was checked to lie within one day"
)]
fn clock(value: SalatValue) -> Result<String, AppError> {
    let minute = value
        .time
        .filter(|_| value.is_normal())
        .map(|hours| (hours * MINUTES_PER_HOUR).round())
        .filter(|minute| (0.0..MINUTES_PER_DAY).contains(minute))
        .ok_or_else(unavailable)? as u32;
    Ok(format!("{:02}:{:02}", minute / 60, minute % 60))
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use persis_times::SalatStatus;
    use service_kit::time::jakarta_tz;

    use super::*;

    const PLACE: Place = Place {
        latitude: -7.2,
        longitude: 107.9,
    };

    #[test]
    fn gives_the_times_of_persis_for_today_and_tomorrow() -> Result<(), AppError> {
        let prayer = prayer_place(PLACE, date(2026, 12, 30), &jakarta_tz())?;

        assert!((prayer.qibla_bearing - 295.1762).abs() < 0.0001);
        assert_eq!(
            prayer.days.first(),
            Some(&PrayerDayDto {
                date: date(2026, 12, 30),
                fajr: "04:10".to_owned(),
                sunrise: "05:29".to_owned(),
                dhuhr: "11:52".to_owned(),
                asr: "15:19".to_owned(),
                maghrib: "18:12".to_owned(),
                isha: "19:25".to_owned(),
            })
        );
        let dates: Vec<Date> = prayer.days.iter().map(|day| day.date).collect();
        assert_eq!(dates, [date(2026, 12, 30), date(2026, 12, 31)]);
        Ok(())
    }

    #[test]
    fn refuses_a_place_without_all_prayer_times() {
        for (latitude, longitude) in [(80.0, 107.9), (-97.0, 107.9), (-7.2, f64::NAN)] {
            let place = Place {
                latitude,
                longitude,
            };
            let refusal = prayer_place(place, date(2026, 12, 30), &jakarta_tz())
                .map_err(|error| error.into_refusal().code);
            assert_eq!(refusal, Err("PRAYER_CALENDAR_UNAVAILABLE".to_owned()));
        }
    }

    #[test]
    fn refuses_a_value_that_is_not_a_time_of_the_day() {
        let value = |time, status| clock(SalatValue { time, status }).is_ok();

        assert!(value(Some(4.5), SalatStatus::Normal));
        assert!(!value(None, SalatStatus::Normal));
        assert!(!value(Some(4.5), SalatStatus::Bright));
        assert!(!value(Some(24.0), SalatStatus::Normal));
        assert!(!value(Some(f64::NAN), SalatStatus::Normal));
    }
}
