use std::sync::Arc;

use jiff::civil::Date;
use service_kit::error::AppError;
use service_kit::time::today_jakarta;
use tokio::sync::Mutex;
use tokio::task::spawn_blocking;

use super::domain::{
    HijriMonthDto, Place, PrayerCalendarDto, PrayerMonthDto, hijri_months, listed_month,
    prayer_month, prayer_place, unavailable,
};
use crate::state::PortalState;

type DayAndMonths = (Date, Vec<HijriMonthDto>);

#[derive(Clone, Default)]
pub(crate) struct HijriMonthsOfDay(Arc<Mutex<Option<DayAndMonths>>>);

impl HijriMonthsOfDay {
    async fn get(&self, today: Date) -> Result<Vec<HijriMonthDto>, AppError> {
        let mut kept = self.0.lock().await;
        if let Some((day, months)) = kept.as_ref()
            && *day == today
        {
            return Ok(months.clone());
        }
        let months = compute(move || hijri_months(today)).await?;
        *kept = Some((today, months.clone()));
        Ok(months)
    }
}

pub(crate) async fn get_public_calendar(
    state: &PortalState,
    months_of_day: &HijriMonthsOfDay,
) -> Result<PrayerCalendarDto, AppError> {
    let today = today_jakarta(&state.tz);
    state
        .public_cache
        .get_or_load(format!("public:prayer-calendar:{today}"), || async {
            let place = school_place(state).await;
            let hijri_months = months_of_day.get(today).await?;
            let tz = state.tz.clone();
            let prayer = match place {
                Some(place) => Some(compute(move || prayer_place(place, today, &tz)).await?),
                None => None,
            };
            Ok(PrayerCalendarDto {
                hijri_months,
                prayer,
            })
        })
        .await
}

pub(crate) async fn get_public_month(
    state: &PortalState,
    year: i16,
    month: i8,
) -> Result<PrayerMonthDto, AppError> {
    let first = listed_month(year, month, today_jakarta(&state.tz))?;
    state
        .public_cache
        .get_or_load(format!("public:prayer-month:{first}"), || async {
            let place = school_place(state).await.ok_or_else(unavailable)?;
            let tz = state.tz.clone();
            compute(move || prayer_month(place, first, &tz)).await
        })
        .await
}

async fn school_place(state: &PortalState) -> Option<Place> {
    let identity = state.school_snapshot.get_snapshot().await.identity?;
    Some(Place {
        latitude: identity.latitude?,
        longitude: identity.longitude?,
    })
}

async fn compute<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    spawn_blocking(work).await.map_err(|error| {
        tracing::error!(%error, "prayer calendar task failed");
        unavailable()
    })?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn turns_a_panic_of_the_calculation_into_a_refusal() {
        let work = || -> Result<(), AppError> {
            std::panic::resume_unwind(Box::new("the calculation stopped"))
        };
        let refusal = compute(work)
            .await
            .map_err(|error| error.into_refusal().code);
        assert_eq!(refusal, Err("PRAYER_CALENDAR_UNAVAILABLE".to_owned()));
    }
}
