use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const DUPLICATE_SCAN_WINDOW_SECONDS: i64 = 60;
pub(crate) const MAX_SCAN_BATCH_SIZE: usize = 500;
pub(crate) const MAX_SCAN_CODE_LEN: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ScanOutcome {
    Accepted,
    Duplicate,
    RejectedUnknown,
    RejectedRevoked,
    RejectedInactive,
    RejectedStale,
}

impl ScanOutcome {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Accepted => "ACCEPTED",
            Self::Duplicate => "DUPLICATE",
            Self::RejectedUnknown => "REJECTED_UNKNOWN",
            Self::RejectedRevoked => "REJECTED_REVOKED",
            Self::RejectedInactive => "REJECTED_INACTIVE",
            Self::RejectedStale => "REJECTED_STALE",
        }
    }

    pub(crate) fn parse_db(raw: &str) -> Result<Self, AppError> {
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
pub(crate) enum ScanDirection {
    CheckIn,
    CheckOut,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ScanReplayRow {
    pub outcome: ScanOutcome,
    pub occurred_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ScanWithDeviceRow {
    pub id: Uuid,
    pub device_id: Uuid,
    pub credential_id: Option<Uuid>,
    pub presented_code: String,
    pub client_event_id: Uuid,
    pub occurred_at: Timestamp,
    pub received_at: Timestamp,
    pub outcome: ScanOutcome,
    pub rejection_reason: Option<String>,
    pub device_name: String,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ListScansFilter {
    pub device_id: Option<Uuid>,
    pub credential_id: Option<Uuid>,
    pub outcome: Option<ScanOutcome>,
    pub from_date: Option<Timestamp>,
    pub to_date: Option<Timestamp>,
}

pub(crate) fn validate_scan_code(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(1..=MAX_SCAN_CODE_LEN).contains(&len) {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("min", 1)
            .with("field", "cardCode")
            .with("max", MAX_SCAN_CODE_LEN));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn local_date_in_tz(instant: Timestamp, tz: &TimeZone) -> Date {
    instant.to_zoned_datetime(tz.clone()).date()
}

pub(crate) fn is_duplicate_scan(occurred_at: Timestamp, recent_accepted: Timestamp) -> bool {
    (occurred_at - recent_accepted).abs() < SignedDuration::from_secs(DUPLICATE_SCAN_WINDOW_SECONDS)
}

pub(crate) fn sort_batch_scans<T>(items: &mut [T], occurred_at: impl Fn(&T) -> Option<Timestamp>) {
    items.sort_by_key(|item| {
        let ts = occurred_at(item);
        (ts.is_none(), ts)
    });
}

#[cfg(test)]
mod tests {
    use platform_core::time::jakarta_tz;

    use super::*;

    fn utc(raw: &str) -> Result<Timestamp, jiff::Error> {
        raw.parse::<Timestamp>()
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
        let expected = jiff::civil::date(2026, 8, 10);
        let tz = jakarta_tz();
        assert_eq!(local_date_in_tz(midnight_wib, &tz), expected);
        assert_eq!(local_date_in_tz(morning_wib, &tz), expected);
        Ok(())
    }

    #[test]
    fn checks_60_second_duplicate_window_exclusively() -> Result<(), Box<dyn std::error::Error>> {
        let t0 = jakarta_tz().to_timestamp(jiff::civil::date(2026, 8, 10).at(7, 0, 0, 0))?;
        assert!(is_duplicate_scan(t0 + SignedDuration::from_secs(59), t0));
        assert!(!is_duplicate_scan(t0 + SignedDuration::from_secs(60), t0));
        assert!(is_duplicate_scan(t0 - SignedDuration::from_secs(10), t0));
        assert!(!is_duplicate_scan(t0 - SignedDuration::from_secs(60), t0));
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
