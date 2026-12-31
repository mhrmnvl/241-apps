use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HijriMonthDto {
    #[schema(format = Date)]
    pub start_date: Date,
    #[schema(minimum = 1, maximum = 12)]
    pub month: i32,
    pub year: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PrayerDayDto {
    #[schema(format = Date)]
    pub date: Date,
    #[schema(example = "04:10")]
    pub fajr: String,
    #[schema(example = "05:32")]
    pub sunrise: String,
    #[schema(example = "11:52")]
    pub dhuhr: String,
    #[schema(example = "15:19")]
    pub asr: String,
    #[schema(example = "18:08")]
    pub maghrib: String,
    #[schema(example = "19:25")]
    pub isha: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PrayerPlaceDto {
    pub qibla_bearing: f64,
    pub days: Vec<PrayerDayDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PrayerMonthDto {
    #[schema(example = "2027-01")]
    pub month: String,
    pub days: Vec<PrayerDayDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PrayerCalendarDto {
    pub hijri_months: Vec<HijriMonthDto>,
    pub prayer: Option<PrayerPlaceDto>,
}
