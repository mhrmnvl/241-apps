use std::collections::HashMap;

use identity_service::config::IdentityConfig;
use platform_core::config::ConfigError;

fn development_env() -> HashMap<String, String> {
    [
        ("NODE_ENV", "development".to_owned()),
        ("DATABASE_URL", "postgresql://localhost/identity".to_owned()),
        ("JWT_SECRET", "a1b2c3d4".repeat(8)),
        ("PROVISIONING_SERVICE_TOKEN", "d4c3b2a1".repeat(8)),
        ("FRONTEND_URL", "http://localhost:5173".to_owned()),
        ("SSO_ACCOUNTS_ORIGIN", "http://localhost:5173".to_owned()),
        (
            "SSO_APPS",
            "account=http://localhost:5174/auth/callback".to_owned(),
        ),
    ]
    .map(|(key, value)| (key.to_owned(), value))
    .into()
}

#[test]
fn config_rejects_short_jwt_secret_outside_production() {
    let mut env = development_env();
    env.insert("JWT_SECRET".to_owned(), "x".repeat(20));
    assert!(matches!(
        IdentityConfig::from_map(&env),
        Err(ConfigError::Invalid("JWT_SECRET", _))
    ));
}

#[test]
fn config_rejects_provisioning_placeholder_outside_production() {
    let mut env = development_env();
    env.insert(
        "PROVISIONING_SERVICE_TOKEN".to_owned(),
        format!("change-me-{}", "x".repeat(30)),
    );
    assert!(matches!(
        IdentityConfig::from_map(&env),
        Err(ConfigError::Invalid("PROVISIONING_SERVICE_TOKEN", _))
    ));
}
