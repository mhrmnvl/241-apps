mod hijri;
mod models;
mod month;
mod prayer;

use jiff::civil::Date;
use service_kit::error::AppError;

pub(crate) use hijri::hijri_months;
pub(crate) use models::{
    HijriMonthDto, PrayerCalendarDto, PrayerDayDto, PrayerMonthDto, PrayerPlaceDto,
};
pub(crate) use month::{listed_month, month_not_found, prayer_month};
pub(crate) use prayer::{Place, prayer_place};

pub(crate) fn unavailable() -> AppError {
    AppError::service_unavailable("PRAYER_CALENDAR_UNAVAILABLE")
}

fn day_after(day: Date) -> Result<Date, AppError> {
    day.tomorrow().map_err(|_| unavailable())
}
