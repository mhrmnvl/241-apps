use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use chrono_tz::Tz;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub const DUPLICATE_SCAN_WINDOW_SECONDS: i64 = 60;
pub const MAX_SCAN_BATCH_SIZE: usize = 500;
pub const MAX_SCAN_CODE_LEN: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ScanOutcome {
    Accepted,
    Duplicate,
    RejectedUnknown,
    RejectedRevoked,
    RejectedInactive,
    RejectedStale,
}

impl ScanOutcome {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Accepted => "ACCEPTED",
            Self::Duplicate => "DUPLICATE",
            Self::RejectedUnknown => "REJECTED_UNKNOWN",
            Self::RejectedRevoked => "REJECTED_REVOKED",
            Self::RejectedInactive => "REJECTED_INACTIVE",
            Self::RejectedStale => "REJECTED_STALE",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "ACCEPTED" => Ok(Self::Accepted),
            "DUPLICATE" => Ok(Self::Duplicate),
            "REJECTED_UNKNOWN" => Ok(Self::RejectedUnknown),
            "REJECTED_REVOKED" => Ok(Self::RejectedRevoked),
            "REJECTED_INACTIVE" => Ok(Self::RejectedInactive),
            "REJECTED_STALE" => Ok(Self::RejectedStale),
            other => Err(AppError::internal(format!(
                "Invalid presence_scans.outcome in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ScanDirection {
    CheckIn,
    CheckOut,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanReplayRow {
    pub outcome: ScanOutcome,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanWithDeviceRow {
    pub id: Uuid,
    pub device_id: Uuid,
    pub credential_id: Option<Uuid>,
    pub presented_code: String,
    pub client_event_id: Uuid,
    pub occurred_at: DateTime<Utc>,
    pub received_at: DateTime<Utc>,
    pub outcome: ScanOutcome,
    pub rejection_reason: Option<String>,
    pub device_name: String,
}

#[derive(Debug, Clone, Default)]
pub struct ListScansFilter {
    pub device_id: Option<Uuid>,
    pub credential_id: Option<Uuid>,
    pub outcome: Option<ScanOutcome>,
    pub date_from: Option<DateTime<Utc>>,
    pub date_to: Option<DateTime<Utc>>,
}

pub fn validate_scan_code(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(1..=MAX_SCAN_CODE_LEN).contains(&len) {
        return Err(AppError::bad_request_code(
            "INVALID_CODE",
            format!("Kode kartu harus antara 1 hingga {MAX_SCAN_CODE_LEN} karakter"),
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn local_date_in_tz(instant: DateTime<Utc>, tz: Tz) -> NaiveDate {
    instant.with_timezone(&tz).date_naive()
}

pub fn is_duplicate_scan(occurred_at: DateTime<Utc>, recent_accepted: DateTime<Utc>) -> bool {
    (occurred_at - recent_accepted).abs() < TimeDelta::seconds(DUPLICATE_SCAN_WINDOW_SECONDS)
}

pub fn sort_batch_scans<T>(items: &mut [T], occurred_at: impl Fn(&T) -> Option<DateTime<Utc>>) {
    items.sort_by_key(|item| {
        let ts = occurred_at(item);
        (ts.is_none(), ts)
    });
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use chrono_tz::Asia::Jakarta;

    use super::*;

    fn utc(raw: &str) -> Result<DateTime<Utc>, chrono::ParseError> {
        DateTime::parse_from_rfc3339(raw).map(|dt| dt.with_timezone(&Utc))
    }

    #[test]
    fn validates_scan_code_bounds() {
        assert_eq!(
            validate_scan_code("  CARD-1 ").ok(),
            Some("CARD-1".to_owned())
        );
        assert!(validate_scan_code("   ").is_err());
        assert!(validate_scan_code(&"a".repeat(65)).is_err());
        assert!(validate_scan_code(&"a".repeat(64)).is_ok());
    }

    #[test]
    fn resolves_jakarta_local_date_across_midnight_and_morning()
    -> Result<(), Box<dyn std::error::Error>> {
        let midnight_wib = utc("2026-08-09T17:00:00Z")?;
        let morning_wib = utc("2026-08-09T23:45:00Z")?;
        let expected = NaiveDate::from_ymd_opt(2026, 8, 10).ok_or("date")?;
        assert_eq!(local_date_in_tz(midnight_wib, Jakarta), expected);
        assert_eq!(local_date_in_tz(morning_wib, Jakarta), expected);
        Ok(())
    }

    #[test]
    fn checks_60_second_duplicate_window_exclusively() -> Result<(), Box<dyn std::error::Error>> {
        let t0 = Jakarta
            .with_ymd_and_hms(2026, 8, 10, 7, 0, 0)
            .single()
            .ok_or("ts")?
            .with_timezone(&Utc);
        assert!(is_duplicate_scan(t0 + TimeDelta::seconds(59), t0));
        assert!(!is_duplicate_scan(t0 + TimeDelta::seconds(60), t0));
        assert!(is_duplicate_scan(t0 - TimeDelta::seconds(10), t0));
        assert!(!is_duplicate_scan(t0 - TimeDelta::seconds(60), t0));
        Ok(())
    }

    #[test]
    fn sorts_batch_scans_oldest_first_with_none_last_stably()
    -> Result<(), Box<dyn std::error::Error>> {
        let t1 = utc("2026-08-10T00:00:00Z")?;
        let t2 = utc("2026-08-10T01:00:00Z")?;
        let mut items = vec![
            (1, Some(t2)),
            (2, None),
            (3, Some(t1)),
            (4, None),
            (5, Some(t2)),
        ];
        sort_batch_scans(&mut items, |x| x.1);
        let ids: Vec<i32> = items.into_iter().map(|x| x.0).collect();
        assert_eq!(ids, vec![3, 1, 5, 2, 4]);
        Ok(())
    }
}
