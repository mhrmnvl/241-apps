use std::collections::HashMap;
use std::time::Duration;

use axum::http::StatusCode;
use identity_service::config::IdentityConfig;
use identity_service::modules::auth::use_cases::refresh::execute_refresh;
use identity_service::shared::sha256_hex;
use identity_service::state::IdentityState;
use jiff_sqlx::Timestamp;
use platform_core::config::ConfigError;
use sqlx::PgPool;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn config(absolute: Option<&str>) -> Result<IdentityConfig, ConfigError> {
    let mut env: HashMap<_, _> = [
        ("DATABASE_URL", "postgresql://localhost/identity".to_owned()),
        ("JWT_SECRET", "a1b2c3d4".repeat(8)),
        ("PROVISIONING_SERVICE_TOKEN", "d4c3b2a1".repeat(8)),
        ("SSO_ACCOUNTS_ORIGIN", "http://localhost:5173".to_owned()),
        (
            "SSO_APPS",
            "account=http://localhost:5173/auth/callback".to_owned(),
        ),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value))
    .collect();
    if let Some(value) = absolute {
        env.insert("SESSION_ABSOLUTE_TTL".to_owned(), value.to_owned());
    }
    IdentityConfig::from_map(&env)
}

#[sqlx::test(migrations = "./migrations")]
async fn defaults_are_60m_idle_and_24h_absolute(pool: PgPool) -> TestResult {
    let state = IdentityState::from_config(pool, config(None)?, reqwest::Client::new());
    assert_eq!(state.jwt.refresh_ttl(), Duration::from_hours(1));
    assert_eq!(state.jwt.absolute_session_ttl(), Duration::from_hours(24));
    Ok(())
}

#[test]
fn rejects_absolute_below_1h_and_above_30d() {
    for input in ["59m", "721h", "1é"] {
        assert!(matches!(
            config(Some(input)),
            Err(ConfigError::Invalid("SESSION_ABSOLUTE_TTL", _))
        ));
    }
    for input in ["1h", "30d"] {
        assert!(config(Some(input)).is_ok());
    }
}

async fn create_user(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO users (identifier, is_active) VALUES ('session-test', true) RETURNING id",
    )
    .fetch_one(pool)
    .await
}

async fn session(
    state: &IdentityState,
    user: Uuid,
    parent: Option<Uuid>,
    expiry_minutes: i32,
    absolute_minutes: i32,
) -> Result<(Uuid, String, Timestamp), Box<dyn std::error::Error>> {
    let sid = Uuid::new_v4();
    let token = state
        .jwt
        .sign_refresh(&user.to_string(), &sid.to_string(), "session-test")?;
    let absolute = sqlx::query_scalar(
        "INSERT INTO auth_sessions (id, user_id, token_hash, parent_session_id, expires_at, absolute_expires_at)
         VALUES ($1, $2, $3, $4, now() + make_interval(mins => $5), now() + make_interval(mins => $6))
         RETURNING absolute_expires_at",
    )
    .bind(sid)
    .bind(user)
    .bind(sha256_hex(&token))
    .bind(parent)
    .bind(expiry_minutes)
    .bind(absolute_minutes)
    .fetch_one(&state.pool)
    .await?;
    Ok((sid, token, absolute))
}

#[sqlx::test(migrations = "./migrations")]
async fn refresh_after_61_minutes_idle_is_rejected(pool: PgPool) -> TestResult {
    let state = IdentityState::from_config(pool, config(None)?, reqwest::Client::new());
    let user = create_user(&state.pool).await?;
    let expiry = i32::try_from(state.jwt.refresh_ttl().as_secs() / 60)? - 61;
    let (_, token, _) = session(&state, user, None, expiry, 24 * 60).await?;
    assert!(
        matches!(execute_refresh(&state, &token, false).await, Err(error) if error.status_code() == StatusCode::UNAUTHORIZED)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn refresh_cannot_extend_past_absolute(pool: PgPool) -> TestResult {
    let state = IdentityState::from_config(pool, config(None)?, reqwest::Client::new());
    let user = create_user(&state.pool).await?;
    let (sid, token, absolute) = session(&state, user, None, 5, 10).await?;
    execute_refresh(&state, &token, false).await?;
    let expiry: Timestamp =
        sqlx::query_scalar("SELECT expires_at FROM auth_sessions WHERE id = $1")
            .bind(sid)
            .fetch_one(&state.pool)
            .await?;
    assert_eq!(expiry, absolute);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn child_session_dies_with_parent_absolute(pool: PgPool) -> TestResult {
    let state = IdentityState::from_config(pool, config(None)?, reqwest::Client::new());
    let user = create_user(&state.pool).await?;
    let parent_expiry = i32::try_from(state.jwt.absolute_session_ttl().as_secs() / 60)? - 1441;
    let (parent, _, _) = session(&state, user, None, 30, parent_expiry).await?;
    let (_, child, _) = session(&state, user, Some(parent), 30, 60).await?;
    assert!(
        matches!(execute_refresh(&state, &child, false).await, Err(error) if error.status_code() == StatusCode::UNAUTHORIZED)
    );
    Ok(())
}
