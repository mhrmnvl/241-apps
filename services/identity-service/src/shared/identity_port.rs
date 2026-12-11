use async_trait::async_trait;
use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::shared::jwt::JwtManager;

#[derive(Clone)]
pub struct LocalIdentityPort {
    pool: PgPool,
    jwt: JwtManager,
}

impl LocalIdentityPort {
    pub fn new(pool: PgPool, jwt: JwtManager) -> Self {
        Self { pool, jwt }
    }
}

#[derive(FromRow)]
struct SessionCheckRow {
    user_id: Uuid,
    revoked_at: Option<jiff_sqlx::Timestamp>,
    expires_at: jiff_sqlx::Timestamp,
    absolute_expires_at: jiff_sqlx::Timestamp,
    parent_session_id: Option<Uuid>,
    parent_revoked_at: Option<jiff_sqlx::Timestamp>,
    parent_expires_at: Option<jiff_sqlx::Timestamp>,
    parent_absolute_expires_at: Option<jiff_sqlx::Timestamp>,
    identifier: String,
    is_active: bool,
    deleted_at: Option<jiff_sqlx::Timestamp>,
}

pub async fn introspect_access_token(
    pool: &PgPool,
    jwt: &JwtManager,
    token: &str,
) -> Result<Option<Identity>, AppError> {
    let now = Timestamp::now();
    let Ok(claims) = jwt.verify_access(token, now.as_second()) else {
        return Ok(None);
    };
    let (Ok(user_id), Ok(session_id)) = (
        Uuid::parse_str(&claims.sub),
        Uuid::parse_str(&claims.session_id),
    ) else {
        return Ok(None);
    };

    let row: Option<SessionCheckRow> = sqlx::query_as(
        "SELECT s.user_id, s.revoked_at, s.expires_at, s.absolute_expires_at,
                s.parent_session_id,
                p.revoked_at AS parent_revoked_at,
                p.expires_at AS parent_expires_at,
                p.absolute_expires_at AS parent_absolute_expires_at,
                u.identifier, u.is_active, u.deleted_at
         FROM auth_sessions s
         JOIN users u ON u.id = s.user_id
         LEFT JOIN auth_sessions p ON p.id = s.parent_session_id
         WHERE s.id = $1",
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };
    if !is_session_row_usable(&row, user_id, now) {
        return Ok(None);
    }

    let (role_codes, permissions) = load_user_grants(pool, user_id).await?;
    Ok(Some(Identity {
        user_id: claims.sub,
        identifier: row.identifier,
        session_id: claims.session_id,
        roles: role_codes,
        permissions,
    }))
}

pub async fn load_user_grants(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<(Vec<String>, Vec<String>), AppError> {
    let role_codes: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT r.code
         FROM user_roles ur
         JOIN roles r ON r.id = ur.role_id
         WHERE ur.user_id = $1
         ORDER BY r.code",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let permissions: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT p.code
         FROM user_roles ur
         JOIN role_permissions rp ON rp.role_id = ur.role_id
         JOIN permissions p ON p.id = rp.permission_id
         WHERE ur.user_id = $1
         ORDER BY p.code",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok((role_codes, permissions))
}

fn is_session_row_usable(row: &SessionCheckRow, expected_user: Uuid, now: Timestamp) -> bool {
    if row.user_id != expected_user || !row.is_active || row.deleted_at.is_some() {
        return false;
    }
    if row.revoked_at.is_some()
        || row.expires_at.to_jiff() <= now
        || row.absolute_expires_at.to_jiff() <= now
    {
        return false;
    }
    if row.parent_session_id.is_some() {
        let parent_ok = row.parent_revoked_at.is_none()
            && row.parent_expires_at.is_some_and(|t| t.to_jiff() > now)
            && row
                .parent_absolute_expires_at
                .is_some_and(|t| t.to_jiff() > now);
        if !parent_ok {
            return false;
        }
    }
    true
}

#[async_trait]
impl IdentityPort for LocalIdentityPort {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        introspect_access_token(&self.pool, &self.jwt, access_token).await
    }
}
