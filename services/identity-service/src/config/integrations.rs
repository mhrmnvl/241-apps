use std::collections::HashMap;

use platform_core::config::ConfigError;
use platform_core::storage::S3StorageConfig;

use super::parse::{parse_parsed, parse_required, parse_string};
use super::{GoogleOAuthConfig, IdentityConfig, S3PresignConfig};

pub(crate) fn parse_optional_s3(
    map: &HashMap<String, String>,
) -> Result<(Option<S3StorageConfig>, Option<S3PresignConfig>), ConfigError> {
    let Some(endpoint) = map
        .get("S3_ENDPOINT")
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
    else {
        return Ok((None, None));
    };
    let region = parse_string(map, "S3_REGION", "us-east-1");
    let bucket = parse_required(map, "S3_BUCKET")?;
    let access_key_id = parse_required(map, "S3_ACCESS_KEY_ID")?;
    let secret_access_key = parse_required(map, "S3_SECRET_ACCESS_KEY")?;
    let public_endpoint = parse_string(map, "S3_PUBLIC_ENDPOINT", &endpoint);
    let expiry_secs =
        parse_parsed(map, "S3_SIGNED_URL_EXPIRY_SECONDS", 3_600u64)?.clamp(60, 604_800);
    let storage = S3StorageConfig {
        endpoint,
        region: region.clone(),
        bucket: bucket.clone(),
        access_key_id: access_key_id.clone(),
        secret_access_key: secret_access_key.clone(),
    };
    let presign = S3PresignConfig {
        public_endpoint,
        region,
        bucket,
        access_key_id,
        secret_access_key,
        expiry_secs,
    };
    Ok((Some(storage), Some(presign)))
}

pub(crate) fn parse_google_config(
    map: &HashMap<String, String>,
) -> Result<Option<GoogleOAuthConfig>, ConfigError> {
    let Some(client_id) = map
        .get("GOOGLE_CLIENT_ID")
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
    else {
        return Ok(None);
    };
    let client_secret = parse_required(map, "GOOGLE_CLIENT_SECRET")?;
    let callback_url = parse_required(map, "GOOGLE_CALLBACK_URL")?;
    let success_redirect_url = parse_required(map, "GOOGLE_OAUTH_SUCCESS_REDIRECT_URL")?;
    let allowlist_raw = parse_string(map, "GOOGLE_OAUTH_REDIRECT_ALLOWLIST", "");
    let redirect_allowlist = allowlist_raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    let signup_enabled = parse_string(map, "GOOGLE_SIGNUP_ENABLED", "false") == "true";
    Ok(Some(GoogleOAuthConfig {
        client_id,
        client_secret,
        callback_url,
        success_redirect_url,
        redirect_allowlist,
        signup_enabled,
    }))
}

pub(crate) fn validate_production_rules(cfg: &IdentityConfig) -> Result<(), ConfigError> {
    if !cfg.is_production() {
        return Ok(());
    }
    if !cfg.sso_accounts_origin.starts_with("https://") {
        return Err(ConfigError::Invalid(
            "SSO_ACCOUNTS_ORIGIN",
            "must use https".to_owned(),
        ));
    }
    if cfg
        .sso_apps
        .values()
        .any(|url| !url.starts_with("https://"))
    {
        return Err(ConfigError::Invalid(
            "SSO_APPS",
            "callbacks must use https".to_owned(),
        ));
    }
    if cfg.frontend_urls.iter().any(|u| u.contains('*')) {
        return Err(ConfigError::Invalid(
            "FRONTEND_URL",
            "cannot use wildcard".to_owned(),
        ));
    }
    validate_prod_secret("JWT_SECRET", &cfg.jwt_secret)?;
    validate_prod_secret(
        "PROVISIONING_SERVICE_TOKEN",
        &cfg.provisioning_service_token,
    )?;
    if let Some(google) = &cfg.google_oauth
        && looks_like_placeholder(&google.client_secret)
    {
        return Err(ConfigError::Invalid(
            "GOOGLE_CLIENT_SECRET",
            "placeholder secret".to_owned(),
        ));
    }
    Ok(())
}

fn validate_prod_secret(key: &'static str, value: &str) -> Result<(), ConfigError> {
    if value.len() < 32 {
        return Err(ConfigError::Invalid(
            key,
            "must be at least 32 chars in production".to_owned(),
        ));
    }
    if looks_like_placeholder(value) {
        return Err(ConfigError::Invalid(
            key,
            "looks like placeholder".to_owned(),
        ));
    }
    Ok(())
}

fn looks_like_placeholder(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains("change-me")
        || lower.contains("change_me")
        || lower.contains("changeme")
        || lower.contains("your-super-secret")
        || lower.contains("your_super_secret")
}
