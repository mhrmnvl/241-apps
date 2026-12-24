use std::time::Duration;

use jiff::tz::TimeZone;
use thiserror::Error;

use crate::secrets::validate_secret;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("missing required environment variable: {0}")]
    Missing(&'static str),
    #[error("invalid environment variable {0}: {1}")]
    Invalid(&'static str, String),
}

#[derive(Debug, Clone)]
pub struct DbConfig {
    pub url: String,
    pub max_connections: u32,
    pub idle_timeout: Duration,
    pub acquire_timeout: Duration,
}

#[derive(Debug, Clone)]
pub struct PlatformConfig {
    pub port: u16,
    pub tokio_worker_threads: usize,
    pub school_time_zone: TimeZone,
    pub db: DbConfig,
    pub identity_service_url: String,
    pub provisioning_service_token: String,
    pub identity_cache_ttl: Duration,
    pub identity_timeout: Duration,
    pub identity_cache_max_entries: usize,
    pub identity_max_concurrent: usize,
}

type Lookup<'a> = Box<dyn Fn(&str) -> Option<String> + 'a>;

pub struct EnvReader<'a> {
    lookup: Lookup<'a>,
}

impl<'a> EnvReader<'a> {
    pub fn new(lookup: impl Fn(&str) -> Option<String> + 'a) -> Self {
        Self {
            lookup: Box::new(lookup),
        }
    }

    #[must_use]
    pub fn process() -> Self {
        Self::new(|key| std::env::var(key).ok())
    }

    #[must_use]
    pub fn optional(&self, key: &str) -> Option<String> {
        (self.lookup)(key)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    }

    pub fn required(&self, key: &'static str) -> Result<String, ConfigError> {
        self.optional(key).ok_or(ConfigError::Missing(key))
    }

    pub fn parsed<T>(&self, key: &'static str, fallback: T) -> Result<T, ConfigError>
    where
        T: std::str::FromStr,
        T::Err: ToString,
    {
        self.optional(key).map_or(Ok(fallback), |raw| {
            raw.parse::<T>()
                .map_err(|err| ConfigError::Invalid(key, err.to_string()))
        })
    }

    pub fn duration(&self, key: &'static str, fallback: Duration) -> Result<Duration, ConfigError> {
        self.optional(key).map_or(Ok(fallback), |raw| {
            parse_duration(&raw).ok_or_else(|| {
                ConfigError::Invalid(
                    key,
                    "must be a whole number with a unit: ms, s, m, h or d".to_owned(),
                )
            })
        })
    }

    pub fn upstream_timeout(&self) -> Result<Duration, ConfigError> {
        self.duration("UPSTREAM_TIMEOUT", Duration::from_secs(10))
    }

    pub fn bulk_request_timeout(&self) -> Result<Duration, ConfigError> {
        Ok(self
            .duration("BULK_REQUEST_TIMEOUT", Duration::from_mins(1))?
            .clamp(Duration::from_secs(15), Duration::from_mins(5)))
    }

    pub fn signed_url_ttl(&self) -> Result<Duration, ConfigError> {
        Ok(self
            .duration("S3_SIGNED_URL_TTL", Duration::from_hours(1))?
            .clamp(Duration::from_mins(1), Duration::from_hours(7 * 24)))
    }

    pub fn time_zone(&self, key: &'static str, fallback: &str) -> Result<TimeZone, ConfigError> {
        let name = self.optional(key).unwrap_or_else(|| fallback.to_owned());
        TimeZone::get(&name).map_err(|err| ConfigError::Invalid(key, err.to_string()))
    }
}

impl DbConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_reader(&EnvReader::process())
    }

    pub fn from_reader(env: &EnvReader) -> Result<Self, ConfigError> {
        Ok(Self {
            url: env.required("DATABASE_URL")?,
            max_connections: env.parsed("DB_MAX_CONNECTIONS", 5u32)?,
            idle_timeout: env.duration("DB_IDLE_TIMEOUT", Duration::from_mins(1))?,
            acquire_timeout: env.duration("DB_ACQUIRE_TIMEOUT", Duration::from_secs(5))?,
        })
    }
}

impl PlatformConfig {
    pub fn from_env(default_port: u16) -> Result<Self, ConfigError> {
        Self::from_reader(&EnvReader::process(), default_port)
    }

    pub fn from_reader(env: &EnvReader, default_port: u16) -> Result<Self, ConfigError> {
        let port = env.parsed("PORT", default_port)?;
        let tokio_worker_threads = env.parsed("TOKIO_WORKER_THREADS", 1usize)?.max(1);
        let school_time_zone = env.time_zone("SCHOOL_TIME_ZONE", "Asia/Jakarta")?;
        let db = DbConfig::from_reader(env)?;
        let provisioning_service_token = env.required("PROVISIONING_SERVICE_TOKEN")?;
        validate_secret("PROVISIONING_SERVICE_TOKEN", &provisioning_service_token)?;
        Ok(Self {
            port,
            tokio_worker_threads,
            school_time_zone,
            db,
            identity_service_url: env.required("IDENTITY_SERVICE_URL")?,
            provisioning_service_token,
            identity_cache_ttl: env.duration("IDENTITY_CACHE_TTL", Duration::from_secs(30))?,
            identity_timeout: env.duration("IDENTITY_TIMEOUT", Duration::from_secs(3))?,
            identity_cache_max_entries: env.parsed("IDENTITY_CACHE_MAX_ENTRIES", 1_000usize)?,
            identity_max_concurrent: env.parsed("IDENTITY_MAX_CONCURRENT_REQUESTS", 100usize)?,
        })
    }
}

fn parse_duration(raw: &str) -> Option<Duration> {
    let (number, unit) = raw.split_at(raw.find(|c: char| !c.is_ascii_digit())?);
    let count: u64 = number.parse().ok()?;
    let seconds = match unit {
        "ms" => return Some(Duration::from_millis(count)),
        "s" => 1,
        "m" => 60,
        "h" => 3_600,
        "d" => 86_400,
        _ => return None,
    };
    count.checked_mul(seconds).map(Duration::from_secs)
}

pub fn required_string(key: &'static str) -> Result<String, ConfigError> {
    EnvReader::process().required(key)
}

pub fn optional_string(key: &'static str, fallback: &str) -> String {
    EnvReader::process()
        .optional(key)
        .unwrap_or_else(|| fallback.to_owned())
}

pub fn optional_parsed<T>(key: &'static str, fallback: T) -> Result<T, ConfigError>
where
    T: std::str::FromStr,
    T::Err: ToString,
{
    EnvReader::process().parsed(key, fallback)
}
