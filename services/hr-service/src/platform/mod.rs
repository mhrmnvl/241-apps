mod account_types;

pub mod academic_lookup;
pub mod account_provisioning;
pub mod presence_lookup;
pub mod profile_lookup;

use chrono::NaiveDate;
use serde::{Deserialize, Deserializer};

use crate::shared::date::parse_flexible_date;

pub(crate) fn deserialize_flexible_date<'de, D>(deserializer: D) -> Result<NaiveDate, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    parse_flexible_date(&raw).map_err(serde::de::Error::custom)
}
