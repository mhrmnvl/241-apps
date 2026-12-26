use jiff::{SignedDuration, Timestamp};
use service_kit::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientPlatform {
    Web,
    Native,
}

#[derive(Debug, Clone, Copy)]
pub struct LateGateInput {
    pub now: Timestamp,
    pub schedule_starts_at: Timestamp,
    pub late_tolerance_minutes: i32,
    pub allow_late_entry: bool,
    pub started_at: Option<Timestamp>,
}

pub fn assert_client_verified(
    platform: ClientPlatform,
    seb_verified: bool,
    allow_web: bool,
) -> Result<(), AppError> {
    if platform == ClientPlatform::Web && !allow_web {
        return Err(AppError::forbidden("WEB_NOT_ALLOWED"));
    }
    if platform == ClientPlatform::Web && !seb_verified {
        return Err(AppError::forbidden("SEB_REQUIRED"));
    }
    Ok(())
}

pub fn assert_not_late(input: LateGateInput) -> Result<(), AppError> {
    let late_from = input.schedule_starts_at
        + SignedDuration::from_mins(i64::from(input.late_tolerance_minutes));
    let reference = input.started_at.unwrap_or(input.now);
    if reference > late_from && !input.allow_late_entry {
        return Err(AppError::forbidden("LATE_ENTRY_FORBIDDEN"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(h: i8, m: i8, s: i8) -> Timestamp {
        jiff::tz::TimeZone::UTC
            .to_timestamp(jiff::civil::date(2026, 11, 2).at(h, m, s, 0))
            .unwrap_or(Timestamp::UNIX_EPOCH)
    }

    #[test]
    fn enforces_web_not_allowed_and_seb_required() {
        assert!(assert_client_verified(ClientPlatform::Native, false, false).is_ok());
        assert!(assert_client_verified(ClientPlatform::Web, true, true).is_ok());

        let web_denied = assert_client_verified(ClientPlatform::Web, true, false).err();
        assert!(matches!(
            web_denied,
            Some(AppError::Forbidden(refusal)) if refusal.code == "WEB_NOT_ALLOWED"
        ));

        let seb_missing = assert_client_verified(ClientPlatform::Web, false, true).err();
        assert!(matches!(
            seb_missing,
            Some(AppError::Forbidden(refusal)) if refusal.code == "SEB_REQUIRED"
        ));
    }

    #[test]
    fn enforces_late_entry_tolerance_and_overrides() {
        let starts = ts(1, 0, 0);
        assert!(
            assert_not_late(LateGateInput {
                now: ts(1, 15, 0),
                schedule_starts_at: starts,
                late_tolerance_minutes: 15,
                allow_late_entry: false,
                started_at: None,
            })
            .is_ok()
        );

        let err = assert_not_late(LateGateInput {
            now: ts(1, 15, 1),
            schedule_starts_at: starts,
            late_tolerance_minutes: 15,
            allow_late_entry: false,
            started_at: None,
        })
        .err();
        assert!(matches!(
            err,
            Some(AppError::Forbidden(refusal)) if refusal.code == "LATE_ENTRY_FORBIDDEN"
        ));

        assert!(
            assert_not_late(LateGateInput {
                now: ts(1, 45, 0),
                schedule_starts_at: starts,
                late_tolerance_minutes: 15,
                allow_late_entry: true,
                started_at: None,
            })
            .is_ok()
        );

        assert!(
            assert_not_late(LateGateInput {
                now: ts(1, 45, 0),
                schedule_starts_at: starts,
                late_tolerance_minutes: 15,
                allow_late_entry: false,
                started_at: Some(ts(1, 5, 0)),
            })
            .is_ok()
        );
    }
}
