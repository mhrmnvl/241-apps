use std::str::FromStr;
use std::time::Duration;

use chrono_tz::Asia::Jakarta;
use platform_core::config::{ConfigError, DbConfig, PlatformConfig};
use platform_core::storage::S3StorageConfig;

pub const DEFAULT_PORT: u16 = 4100;
pub const DEFAULT_UPSTREAM_TIMEOUT_MS: u64 = 10_000;
pub const MIN_UPSTREAM_TIMEOUT_MS: u64 = 1_000;
pub const MAX_UPSTREAM_TIMEOUT_MS: u64 = 60_000;
pub const DEFAULT_BULK_REQUEST_TIMEOUT_SECS: u64 = 60;
pub const MIN_BULK_REQUEST_TIMEOUT_SECS: u64 = 15;
pub const MAX_BULK_REQUEST_TIMEOUT_SECS: u64 = 300;
pub const DEFAULT_BACKGROUND_JOB_INTERVAL_SECS: u64 = 60;
pub const MIN_BACKGROUND_JOB_INTERVAL_SECS: u64 = 10;
pub const MAX_BACKGROUND_JOB_INTERVAL_SECS: u64 = 3_600;
pub const MIN_ACCESS_CODE_SECRET_LEN: usize = 32;

#[derive(Debug, Clone)]
pub struct ExamConfig {
    pub platform: PlatformConfig,
    pub academic_service_url: String,
    pub hr_service_url: String,
    pub student_service_url: String,
    pub assessment_service_url: String,
    pub access_code_secret: String,
    pub allowed_origins: Vec<String>,
    pub s3: S3StorageConfig,
    pub upstream_timeout: Duration,
    pub bulk_request_timeout: Duration,
    pub enable_background_jobs: bool,
    pub background_job_interval: Duration,
}

impl ExamConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_env_with(|key| std::env::var(key).ok())
    }

    pub fn from_env_with<F: Fn(&str) -> Option<String>>(lookup: F) -> Result<Self, ConfigError> {
        let access_code_secret = req(&lookup, "EXAM_ACCESS_CODE_SECRET")?;
        if access_code_secret.len() < MIN_ACCESS_CODE_SECRET_LEN {
            return Err(ConfigError::Invalid(
                "EXAM_ACCESS_CODE_SECRET",
                format!("must be at least {MIN_ACCESS_CODE_SECRET_LEN} characters"),
            ));
        }
        let allowed_origins = parse_allowed_origins(&req(&lookup, "FRONTEND_URL")?)?;
        let upstream_ms = opt(&lookup, "UPSTREAM_TIMEOUT_MS", DEFAULT_UPSTREAM_TIMEOUT_MS)?
            .clamp(MIN_UPSTREAM_TIMEOUT_MS, MAX_UPSTREAM_TIMEOUT_MS);
        let bulk_secs = opt(
            &lookup,
            "BULK_REQUEST_TIMEOUT_SECS",
            DEFAULT_BULK_REQUEST_TIMEOUT_SECS,
        )?
        .clamp(MIN_BULK_REQUEST_TIMEOUT_SECS, MAX_BULK_REQUEST_TIMEOUT_SECS);
        let job_secs = opt(
            &lookup,
            "BACKGROUND_JOB_INTERVAL_SECS",
            DEFAULT_BACKGROUND_JOB_INTERVAL_SECS,
        )?
        .clamp(
            MIN_BACKGROUND_JOB_INTERVAL_SECS,
            MAX_BACKGROUND_JOB_INTERVAL_SECS,
        );
        Ok(Self {
            platform: platform_from_lookup(&lookup)?,
            academic_service_url: req(&lookup, "ACADEMIC_SERVICE_URL")?,
            hr_service_url: req(&lookup, "HR_SERVICE_URL")?,
            student_service_url: req(&lookup, "STUDENT_SERVICE_URL")?,
            assessment_service_url: req(&lookup, "ASSESSMENT_SERVICE_URL")?,
            access_code_secret,
            allowed_origins,
            s3: s3_from_lookup(&lookup)?,
            upstream_timeout: Duration::from_millis(upstream_ms),
            bulk_request_timeout: Duration::from_secs(bulk_secs),
            enable_background_jobs: opt(&lookup, "ENABLE_BACKGROUND_JOBS", true)?,
            background_job_interval: Duration::from_secs(job_secs),
        })
    }
}

fn platform_from_lookup<F: Fn(&str) -> Option<String>>(
    lookup: &F,
) -> Result<PlatformConfig, ConfigError> {
    let db = DbConfig {
        url: req(lookup, "DATABASE_URL")?,
        max_connections: opt(lookup, "DB_MAX_CONNECTIONS", 5u32)?,
        idle_timeout: Duration::from_secs(opt(lookup, "DB_IDLE_TIMEOUT_SECS", 60u64)?),
        acquire_timeout: Duration::from_secs(opt(lookup, "DB_ACQUIRE_TIMEOUT_SECS", 5u64)?),
    };
    let id_ttl = opt(lookup, "IDENTITY_CACHE_TTL_MS", 30_000u64)?;
    let id_timeout = opt(lookup, "IDENTITY_TIMEOUT_MS", 3_000u64)?;
    Ok(PlatformConfig {
        port: opt(lookup, "PORT", DEFAULT_PORT)?,
        tokio_worker_threads: opt(lookup, "TOKIO_WORKER_THREADS", 1usize)?.max(1),
        school_time_zone: opt(lookup, "SCHOOL_TIME_ZONE", Jakarta)?,
        db,
        identity_service_url: req(lookup, "IDENTITY_SERVICE_URL")?,
        provisioning_service_token: req(lookup, "PROVISIONING_SERVICE_TOKEN")?,
        identity_cache_ttl: Duration::from_millis(id_ttl),
        identity_timeout: Duration::from_millis(id_timeout),
        identity_cache_max_entries: opt(lookup, "IDENTITY_CACHE_MAX_ENTRIES", 1_000usize)?,
        identity_max_concurrent: opt(lookup, "IDENTITY_MAX_CONCURRENT_REQUESTS", 100usize)?,
    })
}

fn s3_from_lookup<F: Fn(&str) -> Option<String>>(
    lookup: &F,
) -> Result<S3StorageConfig, ConfigError> {
    Ok(S3StorageConfig {
        endpoint: req(lookup, "S3_ENDPOINT")?,
        region: opt_trimmed(lookup, "S3_REGION").unwrap_or_else(|| "us-east-1".to_owned()),
        bucket: req(lookup, "S3_BUCKET")?,
        access_key_id: req(lookup, "S3_ACCESS_KEY_ID")?,
        secret_access_key: req(lookup, "S3_SECRET_ACCESS_KEY")?,
    })
}

fn parse_allowed_origins(raw: &str) -> Result<Vec<String>, ConfigError> {
    let mut origins = Vec::new();
    for entry in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let parsed = reqwest::Url::parse(entry)
            .map_err(|err| ConfigError::Invalid("FRONTEND_URL", err.to_string()))?;
        if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
            return Err(ConfigError::Invalid(
                "FRONTEND_URL",
                format!("unsupported origin: {entry}"),
            ));
        }
        origins.push(parsed.origin().ascii_serialization());
    }
    if origins.is_empty() {
        return Err(ConfigError::Missing("FRONTEND_URL"));
    }
    Ok(origins)
}

fn opt_trimmed<F: Fn(&str) -> Option<String>>(lookup: &F, key: &'static str) -> Option<String> {
    lookup(key)
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn req<F: Fn(&str) -> Option<String>>(
    lookup: &F,
    key: &'static str,
) -> Result<String, ConfigError> {
    opt_trimmed(lookup, key).ok_or(ConfigError::Missing(key))
}

fn opt<F: Fn(&str) -> Option<String>, T>(
    lookup: &F,
    key: &'static str,
    fallback: T,
) -> Result<T, ConfigError>
where
    T: FromStr,
    T::Err: ToString,
{
    match lookup(key) {
        Some(raw) if !raw.trim().is_empty() => raw
            .trim()
            .parse::<T>()
            .map_err(|err| ConfigError::Invalid(key, err.to_string())),
        _ => Ok(fallback),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use chrono_tz::Asia::Jakarta;

    use super::*;

    fn base_env() -> HashMap<&'static str, String> {
        HashMap::from([
            (
                "DATABASE_URL",
                "postgresql://mts241:mts241@localhost:5432/exam".to_owned(),
            ),
            ("IDENTITY_SERVICE_URL", "http://identity:3001".to_owned()),
            ("ACADEMIC_SERVICE_URL", "http://academic:3002".to_owned()),
            ("HR_SERVICE_URL", "http://hr:3003".to_owned()),
            ("STUDENT_SERVICE_URL", "http://student:3004".to_owned()),
            (
                "ASSESSMENT_SERVICE_URL",
                "http://assessment:3005".to_owned(),
            ),
            (
                "PROVISIONING_SERVICE_TOKEN",
                "provisioning-token-at-least-16".to_owned(),
            ),
            (
                "EXAM_ACCESS_CODE_SECRET",
                "exam-access-code-secret-at-least-32-chars".to_owned(),
            ),
            (
                "FRONTEND_URL",
                "https://exam.mts241.sch.id, http://localhost:5173/".to_owned(),
            ),
            ("S3_ENDPOINT", "http://minio:9000".to_owned()),
            ("S3_BUCKET", "exam-bucket".to_owned()),
            ("S3_ACCESS_KEY_ID", "ak".to_owned()),
            ("S3_SECRET_ACCESS_KEY", "sk".to_owned()),
        ])
    }

    fn load(map: &HashMap<&'static str, String>) -> Result<ExamConfig, ConfigError> {
        ExamConfig::from_env_with(|k| map.get(k).cloned())
    }

    #[test]
    fn parses_defaults_and_normalizes_allowed_origins() -> Result<(), ConfigError> {
        let env = base_env();
        let cfg = load(&env)?;
        assert_eq!(cfg.platform.port, 4100);
        assert_eq!(cfg.platform.tokio_worker_threads, 1);
        assert_eq!(cfg.platform.school_time_zone, Jakarta);
        assert_eq!(cfg.platform.db.max_connections, 5);
        assert_eq!(cfg.s3.region, "us-east-1");
        assert_eq!(cfg.upstream_timeout, Duration::from_secs(10));
        assert_eq!(cfg.bulk_request_timeout, Duration::from_secs(60));
        assert!(cfg.enable_background_jobs);
        assert_eq!(cfg.background_job_interval, Duration::from_secs(60));
        assert_eq!(
            cfg.allowed_origins,
            vec![
                "https://exam.mts241.sch.id".to_owned(),
                "http://localhost:5173".to_owned(),
            ]
        );
        Ok(())
    }

    #[test]
    fn clamps_timeouts_and_job_interval() -> Result<(), ConfigError> {
        let mut env = base_env();
        env.insert("UPSTREAM_TIMEOUT_MS", "50".to_owned());
        env.insert("BULK_REQUEST_TIMEOUT_SECS", "999".to_owned());
        env.insert("BACKGROUND_JOB_INTERVAL_SECS", "2".to_owned());
        env.insert("ENABLE_BACKGROUND_JOBS", "false".to_owned());
        let cfg = load(&env)?;
        assert_eq!(cfg.upstream_timeout, Duration::from_millis(1_000));
        assert_eq!(cfg.bulk_request_timeout, Duration::from_secs(300));
        assert_eq!(cfg.background_job_interval, Duration::from_secs(10));
        assert!(!cfg.enable_background_jobs);
        Ok(())
    }

    #[test]
    fn rejects_short_access_code_secret() {
        let mut env = base_env();
        env.insert("EXAM_ACCESS_CODE_SECRET", "too-short".to_owned());
        let err = load(&env).err();
        assert!(matches!(
            err,
            Some(ConfigError::Invalid("EXAM_ACCESS_CODE_SECRET", _))
        ));
    }

    #[test]
    fn rejects_invalid_or_missing_frontend_url() {
        let mut env = base_env();
        env.insert("FRONTEND_URL", "not-a-valid-url".to_owned());
        assert!(matches!(
            load(&env).err(),
            Some(ConfigError::Invalid("FRONTEND_URL", _))
        ));

        env.remove("FRONTEND_URL");
        assert!(matches!(
            load(&env).err(),
            Some(ConfigError::Missing("FRONTEND_URL"))
        ));
    }
}
