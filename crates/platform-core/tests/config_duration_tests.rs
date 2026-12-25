use std::time::Duration;

use platform_core::config::{ConfigError, DbConfig, EnvReader};

const FALLBACK: Duration = Duration::from_secs(7);

fn read(value: &'static str) -> Result<Duration, ConfigError> {
    EnvReader::new(|_| Some(value.to_owned())).duration("UPSTREAM_TIMEOUT", FALLBACK)
}

fn bulk(value: Option<&'static str>) -> Result<Duration, ConfigError> {
    EnvReader::new(|_| value.map(str::to_owned)).bulk_request_timeout()
}

#[test]
fn reads_a_duration_with_its_unit() -> Result<(), ConfigError> {
    for (raw, millis) in [
        ("500ms", 500),
        ("60s", 60_000),
        ("15m", 900_000),
        (" 24h ", 86_400_000),
        ("7d", 604_800_000),
        ("0s", 0),
    ] {
        assert_eq!(read(raw)?, Duration::from_millis(millis), "{raw}");
    }
    assert_eq!(read("  ")?, FALLBACK);
    Ok(())
}

#[test]
fn refuses_a_duration_without_a_known_unit() {
    for raw in [
        "60",
        "60000",
        "s",
        "1.5s",
        "-1s",
        "10 s",
        "3w",
        "99999999999999999999d",
        "9é",
    ] {
        assert!(
            matches!(read(raw), Err(ConfigError::Invalid("UPSTREAM_TIMEOUT", _))),
            "{raw}"
        );
    }
}

#[test]
fn keeps_the_bulk_limit_between_15_seconds_and_5_minutes() -> Result<(), ConfigError> {
    assert_eq!(bulk(None)?, Duration::from_mins(1));
    assert_eq!(bulk(Some("5s"))?, Duration::from_secs(15));
    assert_eq!(bulk(Some("90s"))?, Duration::from_secs(90));
    assert_eq!(bulk(Some("1h"))?, Duration::from_mins(5));
    Ok(())
}

#[test]
fn reads_the_pool_limits() -> Result<(), ConfigError> {
    let env = EnvReader::new(|key| match key {
        "DATABASE_URL" => Some("postgresql://localhost/x".to_owned()),
        "DB_IDLE_TIMEOUT" => Some("2m".to_owned()),
        _ => None,
    });
    let db = DbConfig::from_reader(&env)?;
    assert_eq!(db.idle_timeout, Duration::from_mins(2));
    assert_eq!(db.acquire_timeout, Duration::from_secs(5));
    Ok(())
}
