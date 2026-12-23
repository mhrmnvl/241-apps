use std::fmt::Write as _;

use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use rand::Rng;

use crate::modules::auth::domain::AuthPasswordResetRequestResponseDto;
use crate::modules::auth::repo::{commands, queries};
use crate::modules::auth::session_policy::{is_applicant, is_staff};
use crate::shared::sha256_hex;
use crate::state::IdentityState;

const GENERIC_MSG: &str =
    "If the account is registered, password reset instructions have been sent by email.";

pub async fn execute(
    state: &IdentityState,
    login: &str,
) -> Result<AuthPasswordResetRequestResponseDto, AppError> {
    let generic = || AuthPasswordResetRequestResponseDto {
        success: true,
        message: GENERIC_MSG.to_owned(),
        debug_token: None,
    };
    let Some(user) = queries::find_user_by_login(&state.pool, login).await? else {
        return Ok(generic());
    };
    if !user.is_active || user.deleted_at.is_some() {
        return Ok(generic());
    }
    let email = user
        .profile_email
        .as_deref()
        .filter(|e| !e.trim().is_empty())
        .or_else(|| {
            user.username
                .contains('@')
                .then_some(user.username.as_str())
        });
    let Some(email) = email else {
        return Ok(generic());
    };

    let token = random_hex_32();
    let token_hash = sha256_hex(&token);
    let expires_at = Timestamp::now()
        .checked_add(SignedDuration::from_mins(15))
        .unwrap_or(Timestamp::MAX);
    commands::create_password_reset_token(&state.pool, user.id, &token_hash, expires_at).await?;

    let reset_url = format!(
        "{}/reset-password?token={token}",
        reset_origin(state, &user.role_codes)
    );
    let sent = state
        .email_sender
        .send_email(
            email,
            "Reset Password Akun SIAKAD",
            &build_reset_email_html(&reset_url),
        )
        .await;
    let debug_token = finalize_reset_delivery(state, user.id, token, sent);
    Ok(AuthPasswordResetRequestResponseDto {
        success: true,
        message: GENERIC_MSG.to_owned(),
        debug_token,
    })
}

fn finalize_reset_delivery(
    state: &IdentityState,
    user_id: uuid::Uuid,
    token: String,
    sent: bool,
) -> Option<String> {
    if state.config.is_production() {
        log_prod_failure(user_id, sent);
        return None;
    }
    Some(token)
}

fn log_prod_failure(user_id: uuid::Uuid, sent: bool) {
    if !sent {
        tracing::error!(user_id = %user_id, "password reset email was not sent");
    }
}

fn reset_origin(state: &IdentityState, role_codes: &[String]) -> String {
    if is_applicant(role_codes)
        && !is_staff(role_codes)
        && let Some(admission_cb) = state.config.sso_apps.get("admission")
        && let Ok(parsed) = reqwest::Url::parse(admission_cb)
    {
        return parsed.origin().ascii_serialization();
    }
    state.config.sso_accounts_origin.clone()
}

fn random_hex_32() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let mut out = String::with_capacity(64);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn build_reset_email_html(reset_url: &str) -> String {
    format!(
        "<div style=\"font-family: sans-serif; max-width: 600px; margin: 0 auto; padding: 20px;\">\
         <h2>Permintaan Reset Password</h2>\
         <p>Klik tautan berikut untuk mengganti password akun SIAKAD Anda:</p>\
         <p><a href=\"{reset_url}\">Reset Password</a></p>\
         <p>Tautan ini berlaku selama 15 menit.</p></div>"
    )
}
