use std::collections::HashMap;
use std::time::Duration;

use platform_core::config::ConfigError;

use crate::catalog;

pub(crate) fn parse_required(
    map: &HashMap<String, String>,
    key: &'static str,
) -> Result<String, ConfigError> {
    map.get(key)
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .ok_or(ConfigError::Missing(key))
}

pub(crate) fn parse_string(
    map: &HashMap<String, String>,
    key: &'static str,
    fallback: &str,
) -> String {
    map.get(key)
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

pub(crate) fn parse_parsed<T>(
    map: &HashMap<String, String>,
    key: &'static str,
    fallback: T,
) -> Result<T, ConfigError>
where
    T: std::str::FromStr,
    T::Err: ToString,
{
    match map.get(key) {
        Some(raw) if !raw.trim().is_empty() => raw
            .trim()
            .parse::<T>()
            .map_err(|err| ConfigError::Invalid(key, err.to_string())),
        _ => Ok(fallback),
    }
}

pub(crate) fn parse_clamped_u64(
    map: &HashMap<String, String>,
    key: &'static str,
    fallback: u64,
    min: u64,
    max: u64,
) -> Result<u64, ConfigError> {
    let val = parse_parsed(map, key, fallback)?;
    if val < min || val > max {
        return Err(ConfigError::Invalid(
            key,
            format!("must be between {min} and {max}"),
        ));
    }
    Ok(val)
}

pub(crate) fn parse_clamped_u32(
    map: &HashMap<String, String>,
    key: &'static str,
    fallback: u32,
    min: u32,
    max: u32,
) -> Result<u32, ConfigError> {
    let val = parse_parsed(map, key, fallback)?;
    if val < min || val > max {
        return Err(ConfigError::Invalid(
            key,
            format!("must be between {min} and {max}"),
        ));
    }
    Ok(val)
}

pub fn parse_duration_str(key: &'static str, raw: &str) -> Result<Duration, ConfigError> {
    let trimmed = raw.trim();
    if trimmed.len() < 2 || !trimmed.is_ascii() {
        return Err(ConfigError::Invalid(
            key,
            "must match <number><s|m|h|d>".to_owned(),
        ));
    }
    let (num_part, unit) = trimmed.split_at(trimmed.len() - 1);
    let count: u64 = num_part
        .parse()
        .map_err(|_| ConfigError::Invalid(key, "invalid duration number".to_owned()))?;
    if count == 0 {
        return Err(ConfigError::Invalid(
            key,
            "duration must be positive".to_owned(),
        ));
    }
    let multiplier = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3_600,
        "d" => 86_400,
        _ => {
            return Err(ConfigError::Invalid(
                key,
                "unit must be s, m, h, or d".to_owned(),
            ));
        }
    };
    Ok(Duration::from_secs(count.saturating_mul(multiplier)))
}

pub fn parse_sso_apps(value: &str) -> Result<HashMap<String, String>, ConfigError> {
    let mut apps = HashMap::new();
    for entry in value.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let Some((key, url)) = entry.split_once('=') else {
            return Err(ConfigError::Invalid(
                "SSO_APPS",
                format!("malformed entry: {entry}"),
            ));
        };
        let key = key.trim();
        let url = url.trim();
        if !catalog::is_sso_app_key(key) {
            return Err(ConfigError::Invalid(
                "SSO_APPS",
                format!("unknown app: {key}"),
            ));
        }
        if apps.contains_key(key) {
            return Err(ConfigError::Invalid(
                "SSO_APPS",
                format!("duplicate app: {key}"),
            ));
        }
        reqwest::Url::parse(url)
            .map_err(|_| ConfigError::Invalid("SSO_APPS", format!("invalid url for {key}")))?;
        apps.insert(key.to_owned(), url.to_owned());
    }
    if !apps.contains_key("account") {
        return Err(ConfigError::Invalid(
            "SSO_APPS",
            "must register account".to_owned(),
        ));
    }
    Ok(apps)
}

pub(crate) fn parse_frontend_urls(
    map: &HashMap<String, String>,
) -> Result<Vec<String>, ConfigError> {
    let raw = parse_string(map, "FRONTEND_URL", "http://localhost:5173");
    let urls: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    if urls.is_empty() {
        return Err(ConfigError::Invalid(
            "FRONTEND_URL",
            "must not be empty".to_owned(),
        ));
    }
    for url in &urls {
        if url != "*" && reqwest::Url::parse(url).is_err() {
            return Err(ConfigError::Invalid(
                "FRONTEND_URL",
                format!("invalid url: {url}"),
            ));
        }
    }
    Ok(urls)
}
