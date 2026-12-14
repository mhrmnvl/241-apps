use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::cipher::RdmCredentialCipher;
use super::super::dtos_push::{
    RdmAccountResponseDto, RdmPushStatus, RdmPushStep, SaveRdmAccountRequest,
};
use super::super::gateway::RdmSession;
use super::super::repo::push_repo;
use super::push_rdm_helpers::{PushFailure, PushStop};
use crate::config::RdmPushConfig;
use crate::platform::academic_lookup::TeachingAssignmentDetail;
use crate::state::AssessmentState;

pub const RDM_NOT_CONFIGURED_MESSAGE: &str = "Integrasi RDM belum dikonfigurasi";

const MAX_USERNAME_LEN: usize = 100;
const MAX_PASSWORD_LEN: usize = 200;

#[derive(Debug)]
pub enum SaveAccountError {
    App(AppError),
    BadGateway(String),
}

impl From<AppError> for SaveAccountError {
    fn from(value: AppError) -> Self {
        Self::App(value)
    }
}

pub fn require_cipher(config: &RdmPushConfig) -> Result<RdmCredentialCipher, AppError> {
    if !config.configured() {
        return Err(AppError::service_unavailable(RDM_NOT_CONFIGURED_MESSAGE));
    }
    let key = config
        .key_bytes()
        .ok_or_else(|| AppError::service_unavailable(RDM_NOT_CONFIGURED_MESSAGE))?;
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
    let account = push_repo::find_account_by_user(&state.pool, user_id).await?;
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
) -> Result<RdmAccountResponseDto, SaveAccountError> {
    let username = req.username.trim().to_owned();
    if username.is_empty() || username.chars().count() > MAX_USERNAME_LEN {
        return Err(SaveAccountError::App(AppError::bad_request(
            "Username RDM wajib diisi maksimal 100 karakter",
        )));
    }
    if req.password.is_empty() || req.password.chars().count() > MAX_PASSWORD_LEN {
        return Err(SaveAccountError::App(AppError::bad_request(
            "Password RDM wajib diisi maksimal 200 karakter",
        )));
    }
    let cipher = require_cipher(&state.rdm_config)?;
    if let Err(err) = state
        .rdm_gateway
        .open_session(&username, &req.password)
        .await
    {
        let message = format!("RDM: {}", err.message);
        return Err(if err.auth {
            SaveAccountError::App(AppError::bad_request(message))
        } else {
            SaveAccountError::BadGateway(message)
        });
    }
    let verified_at = Timestamp::now();
    let ciphertext = cipher.encrypt(&req.password)?;
    push_repo::upsert_account(&state.pool, user_id, &username, &ciphertext, verified_at).await?;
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
        return Err(PushStop {
            status: RdmPushStatus::Skipped,
            step: RdmPushStep::Login,
            message: "Guru pengampu belum menyimpan akun RDM".to_owned(),
            differences: Vec::new(),
        }
        .into());
    };
    let Some(account) = push_repo::find_account_by_user(&state.pool, user_id).await? else {
        return Err(PushStop {
            status: RdmPushStatus::Skipped,
            step: RdmPushStep::Login,
            message: "Guru pengampu belum menyimpan akun RDM".to_owned(),
            differences: Vec::new(),
        }
        .into());
    };
    if account.verified_at.is_none() {
        return Err(PushStop {
            status: RdmPushStatus::Skipped,
            step: RdmPushStep::Login,
            message: "Akun RDM guru pengampu perlu disimpan ulang".to_owned(),
            differences: Vec::new(),
        }
        .into());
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
                push_repo::mark_account_unverified(&state.pool, user_id).await?;
            }
            Err(PushFailure::Gateway(err))
        }
    }
}
