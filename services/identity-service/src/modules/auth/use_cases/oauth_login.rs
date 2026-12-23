use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use uuid::Uuid;

use crate::catalog;
use crate::modules::auth::domain::VerifiedUser;
use crate::modules::auth::oauth_redirect::{OAuthIntent, OAuthOutcome};
use crate::modules::auth::repo::{commands, queries};
use crate::modules::auth::session_policy::{is_applicant, is_staff, slid_expiry};
use crate::platform::google_oauth::GoogleUserInfo;
use crate::shared::sha256_hex;
use crate::state::IdentityState;

use super::central_session::{OpenedCentralSession, open_central_session};

const DEACTIVATED_MESSAGE: &str = "Akun Anda dinonaktifkan. Hubungi administrator.";

pub struct ResolvedOAuthUser {
    pub user: Option<VerifiedUser>,
    pub outcome: Option<OAuthOutcome>,
}

pub enum ApplicantOAuthResult {
    RedirectOnly {
        outcome: OAuthOutcome,
    },
    Authenticated {
        refresh_token: String,
        refresh_max_age_secs: i64,
        profile_incomplete: bool,
        outcome: Option<OAuthOutcome>,
    },
}

async fn find_existing_oauth_user(
    state: &IdentityState,
    info: &GoogleUserInfo,
    intent: OAuthIntent,
) -> Result<Option<ResolvedOAuthUser>, AppError> {
    if let Some(cfg) = &state.config.google_oauth
        && !info.matches_hosted_domain(cfg)
    {
        return Err(AppError::Forbidden {
            code: Some("GOOGLE_DOMAIN_NOT_ALLOWED".to_owned()),
            message: "Gunakan akun Google sekolah.".to_owned(),
        });
    }
    if let Some(uid) =
        queries::find_oauth_account_user_id(&state.pool, "google", &info.provider_user_id).await?
    {
        let user = queries::find_user_by_id(&state.pool, uid)
            .await?
            .ok_or_else(|| AppError::unauthorized(DEACTIVATED_MESSAGE))?;
        let outcome = (intent == OAuthIntent::Signup).then_some(OAuthOutcome::SignupExisting);
        return Ok(Some(ResolvedOAuthUser {
            user: Some(user),
            outcome,
        }));
    }

    if !info.email_verified {
        return Err(AppError::unauthorized(
            "Email akun Google Anda belum terverifikasi",
        ));
    }

    if let Some(matched) = queries::find_user_by_email(&state.pool, &info.email).await? {
        commands::link_oauth_account(
            &state.pool,
            matched.id,
            "google",
            &info.provider_user_id,
            &info.email,
        )
        .await?;
        let outcome = (intent == OAuthIntent::Signup).then_some(OAuthOutcome::SignupExisting);
        return Ok(Some(ResolvedOAuthUser {
            user: Some(matched),
            outcome,
        }));
    }

    Ok(None)
}

pub async fn resolve_oauth_user(
    state: &IdentityState,
    info: &GoogleUserInfo,
    intent: OAuthIntent,
) -> Result<ResolvedOAuthUser, AppError> {
    if let Some(existing) = find_existing_oauth_user(state, info, intent).await? {
        return Ok(existing);
    }
    create_new_oauth_user(state, info, intent).await
}

async fn create_new_oauth_user(
    state: &IdentityState,
    info: &GoogleUserInfo,
    intent: OAuthIntent,
) -> Result<ResolvedOAuthUser, AppError> {
    let signup_enabled = state
        .config
        .google_oauth
        .as_ref()
        .is_some_and(|g| g.signup_enabled);
    if !signup_enabled {
        return Ok(ResolvedOAuthUser {
            user: None,
            outcome: Some(OAuthOutcome::SignupDisabled),
        });
    }
    let role_code = (intent == OAuthIntent::Signup).then_some(catalog::applicant_role_code());
    let uid = commands::create_user_from_oauth(
        &state.pool,
        &info.email,
        "google",
        &info.provider_user_id,
        &info.email,
        role_code,
    )
    .await?;
    let user = queries::find_user_by_id(&state.pool, uid)
        .await?
        .ok_or_else(|| AppError::internal("created oauth user missing"))?;
    let outcome = (intent == OAuthIntent::Signup).then_some(OAuthOutcome::SignupCreated);
    Ok(ResolvedOAuthUser {
        user: Some(user),
        outcome,
    })
}

pub async fn execute_applicant_oauth(
    state: &IdentityState,
    info: &GoogleUserInfo,
    intent: OAuthIntent,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> Result<ApplicantOAuthResult, AppError> {
    let resolved = resolve_oauth_user(state, info, intent).await?;
    let Some(user) = resolved.user else {
        return Ok(ApplicantOAuthResult::RedirectOnly {
            outcome: OAuthOutcome::SignupDisabled,
        });
    };
    if !user.is_active || user.deleted_at.is_some() {
        return Err(AppError::unauthorized(DEACTIVATED_MESSAGE));
    }
    if !user.role_codes.is_empty() && !is_applicant(&user.role_codes) {
        return Ok(ApplicantOAuthResult::RedirectOnly {
            outcome: OAuthOutcome::StaffAccount,
        });
    }
    let session_id = Uuid::new_v4();
    let refresh_token = state.jwt.sign_refresh(
        &user.id.to_string(),
        &session_id.to_string(),
        &user.username,
    )?;
    let token_hash = sha256_hex(&refresh_token);
    let now = Timestamp::now();
    let abs_secs = i64::try_from(state.jwt.absolute_session_ttl().as_secs()).unwrap_or(2_592_000);
    let absolute_expires_at = now + SignedDuration::from_secs(abs_secs);
    let expires_at = slid_expiry(now, state.jwt.refresh_ttl(), absolute_expires_at);
    let refresh_max_age_secs = expires_at.duration_since(now).as_secs().max(0);

    commands::create_session(
        &state.pool,
        &commands::NewSession {
            id: session_id,
            user_id: user.id,
            token_hash: &token_hash,
            user_agent,
            ip_address,
            expires_at,
            absolute_expires_at,
            parent_session_id: None,
            app_key: None,
        },
    )
    .await?;
    let _ = commands::touch_last_login(&state.pool, user.id).await;

    Ok(ApplicantOAuthResult::Authenticated {
        refresh_token,
        refresh_max_age_secs,
        profile_incomplete: !user.has_profile,
        outcome: resolved.outcome,
    })
}

pub async fn execute_sso_oauth(
    state: &IdentityState,
    info: &GoogleUserInfo,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> Result<Option<OpenedCentralSession>, AppError> {
    let Some(resolved) = find_existing_oauth_user(state, info, OAuthIntent::Signin).await? else {
        return Ok(None);
    };
    let Some(user) = resolved.user else {
        return Ok(None);
    };
    if !user.is_active || user.deleted_at.is_some() || !is_staff(&user.role_codes) {
        return Ok(None);
    }
    let _ = commands::touch_last_login(&state.pool, user.id).await;
    Ok(Some(
        open_central_session(state, user.id, user_agent, ip_address).await?,
    ))
}
