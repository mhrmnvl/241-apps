use service_kit::error::AppError;

use super::super::domain::{RdmSetting, validate_rdm_setting};
use super::super::dto::{RdmSettingDto, ReplaceRdmSettingRequest};
use super::super::repo;
use crate::state::AssessmentState;

pub(crate) async fn get_setting(state: &AssessmentState) -> Result<RdmSettingDto, AppError> {
    Ok(repo::get_setting(&state.pool).await?.into())
}

pub(crate) async fn replace_setting(
    state: &AssessmentState,
    req: ReplaceRdmSettingRequest,
) -> Result<RdmSettingDto, AppError> {
    let setting = RdmSetting {
        summative_types: req.summative_types,
        sas_type: req.sas_type,
    };
    validate_rdm_setting(&setting)?;
    Ok(repo::replace_setting(&state.pool, &setting).await?.into())
}
