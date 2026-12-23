use std::process::Command;

use academic_service::shared::time_format::require_date;
use jiff::civil::date;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn parse_flexible_date_accepts_date_and_rfc3339_and_rejects_invalid() -> TestResult {
    let expected = date(2026, 7, 15);
    assert_eq!(require_date("2026-07-15")?, expected);
    assert_eq!(require_date("2026-07-15T00:00:00.000Z")?, expected);
    assert_eq!(require_date("2026-07-15T07:30:00+07:00")?, expected);

    for invalid in [
        "invalid",
        "2026-02-30",
        "2026-7-5",
        "2026-07-15Tgarbage",
        "",
    ] {
        assert!(
            require_date(invalid).is_err(),
            "expected error for {invalid}"
        );
    }
    let message = |raw: &str| require_date(raw).err().map(|err| err.to_string());
    assert_eq!(
        message("2026-02-30").as_deref(),
        Some("Tanggal tidak valid")
    );
    assert_eq!(
        message("2026-7-5").as_deref(),
        Some("Format tanggal tidak valid, gunakan YYYY-MM-DD")
    );
    Ok(())
}

#[test]
fn migrate_and_healthcheck_win_over_the_seed_flags() -> TestResult {
    let stderr = |flag: &str| -> Result<String, std::io::Error> {
        let output = Command::new(env!("CARGO_BIN_EXE_academic-service"))
            .args(["--seed-reference-data", flag])
            .env("APP_ENV", "production")
            .env("PORT", "1")
            .env_remove("DATABASE_URL")
            .output()?;
        assert!(!output.status.success());
        Ok(String::from_utf8_lossy(&output.stderr).into_owned())
    };
    assert!(stderr("--migrate")?.contains("DATABASE_URL"));
    assert!(stderr("--healthcheck")?.contains("127.0.0.1:1/health"));
    Ok(())
}
