use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::cipher::RdmCredentialCipher;
use super::super::dtos_push::{RdmAccountResponseDto, RdmPushStep, SaveRdmAccountRequest};
use super::super::gateway::RdmSession;
use super::super::repo::account_repo;
use super::push_rdm_helpers::{PushFailure, PushStop};
use crate::config::RdmPushConfig;
use crate::platform::academic_lookup::TeachingAssignmentDetail;
use crate::state::AssessmentState;

const MAX_USERNAME_LEN: usize = 100;
const MAX_PASSWORD_LEN: usize = 200;

pub fn require_cipher(config: &RdmPushConfig) -> Result<RdmCredentialCipher, AppError> {
    if !config.configured() {
        return Err(AppError::service_unavailable("RDM_NOT_CONFIGURED"));
    }
    let key = config
        .key_bytes()
        .ok_or_else(|| AppError::service_unavailable("RDM_NOT_CONFIGURED"))?;
    Ok(RdmCredentialCipher::new(*key))
}

pub async fn get_account(
    state: &AssessmentState,
    user_id: Uuid,
) -> Result<RdmAccountResponseDto, AppError> {
    if !state.rdm_config.configured() {
        return Ok(RdmAccountResponseDto {
            configured: false,
            username: None,
            verified_at: None,
        });
    }
    let account = account_repo::find_account_by_user(&state.pool, user_id).await?;
    Ok(RdmAccountResponseDto {
        configured: true,
        username: account.as_ref().map(|a| a.username.clone()),
        verified_at: account.and_then(|a| a.verified_at),
    })
}

pub async fn save_account(
    state: &AssessmentState,
    user_id: Uuid,
    req: SaveRdmAccountRequest,
) -> Result<RdmAccountResponseDto, AppError> {
    let username = req.username.trim().to_owned();
    if username.is_empty() || username.chars().count() > MAX_USERNAME_LEN {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "rdmUsername")
            .with("min", 1)
            .with("max", MAX_USERNAME_LEN));
    }
    if req.password.is_empty() || req.password.chars().count() > MAX_PASSWORD_LEN {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "rdmPassword")
            .with("min", 1)
            .with("max", MAX_PASSWORD_LEN));
    }
    let cipher = require_cipher(&state.rdm_config)?;
    if let Err(err) = state
        .rdm_gateway
        .open_session(&username, &req.password)
        .await
    {
        return Err(if err.auth {
            AppError::BadRequest(err.refusal)
        } else {
            AppError::ServiceUnavailable(err.refusal)
        });
    }
    let verified_at = Timestamp::now();
    let ciphertext = cipher.encrypt(&req.password)?;
    account_repo::upsert_account(&state.pool, user_id, &username, &ciphertext, verified_at).await?;
    Ok(RdmAccountResponseDto {
        configured: true,
        username: Some(username),
        verified_at: Some(verified_at),
    })
}

pub(super) async fn login_teacher(
    state: &AssessmentState,
    detail: &TeachingAssignmentDetail,
    cipher: &RdmCredentialCipher,
) -> Result<Box<dyn RdmSession>, PushFailure> {
    let Some(user_id) = detail.employee_user_id else {
        return Err(PushStop::skipped(RdmPushStep::Login, "RDM_ACCOUNT_NOT_SAVED").into());
    };
    let Some(account) = account_repo::find_account_by_user(&state.pool, user_id).await? else {
        return Err(PushStop::skipped(RdmPushStep::Login, "RDM_ACCOUNT_NOT_SAVED").into());
    };
    if account.verified_at.is_none() {
        return Err(PushStop::skipped(RdmPushStep::Login, "RDM_ACCOUNT_NEEDS_RESAVE").into());
    }
    let password = cipher.decrypt(&account.password_ciphertext)?;
    match state
        .rdm_gateway
        .open_session(&account.username, &password)
        .await
    {
        Ok(session) => Ok(session),
        Err(err) => {
            if err.auth {
                account_repo::mark_account_unverified(&state.pool, user_id).await?;
            }
            Err(PushFailure::Gateway(err))
        }
    }
}
