use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;

pub fn jakarta_date(instant: DateTime<Utc>, tz: Tz) -> NaiveDate {
    instant.with_timezone(&tz).date_naive()
}

pub fn today_jakarta(tz: Tz) -> NaiveDate {
    jakarta_date(Utc::now(), tz)
}
