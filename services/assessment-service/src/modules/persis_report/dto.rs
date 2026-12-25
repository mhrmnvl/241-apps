use std::collections::BTreeMap;

use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::text::optional_text;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::domain::{PersisReportSetting, SUBJECTS};

const BAND_COUNT: usize = 5;
const MAX_NAME_LENGTH: usize = 120;
const MAX_DESCRIPTION_LENGTH: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersisSubjectMappingDto {
    pub persis_name: String,
    pub app_subject: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersisBandDescriptionsDto {
    pub persis_name: String,
    #[schema(min_items = 5, max_items = 5)]
    pub descriptions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersisReportSettingDto {
    pub subject_mapping: Vec<PersisSubjectMappingDto>,
    pub band_descriptions: Vec<PersisBandDescriptionsDto>,
    #[schema(minimum = 0, maximum = 100)]
    pub above_target_min: i32,
    #[schema(minimum = 0, maximum = 100)]
    pub on_target_min: i32,
}

impl From<PersisReportSetting> for PersisReportSettingDto {
    fn from(setting: PersisReportSetting) -> Self {
        let known = SUBJECTS.iter().map(|(name, _)| *name);
        let extra = setting
            .subject_mapping
            .keys()
            .map(String::as_str)
            .filter(|name| SUBJECTS.iter().all(|(known, _)| known != name));
        let names: Vec<&str> = known.chain(extra).collect();
        Self {
            subject_mapping: names
                .iter()
                .map(|name| PersisSubjectMappingDto {
                    persis_name: (*name).to_owned(),
                    app_subject: setting.source_subject(name).map(str::to_owned),
                })
                .collect(),
            band_descriptions: names
                .iter()
                .map(|name| PersisBandDescriptionsDto {
                    persis_name: (*name).to_owned(),
                    descriptions: setting.descriptions(name),
                })
                .collect(),
            above_target_min: setting.above_target_min,
            on_target_min: setting.on_target_min,
        }
    }
}

impl TryFrom<PersisReportSettingDto> for PersisReportSetting {
    type Error = AppError;

    fn try_from(dto: PersisReportSettingDto) -> Result<Self, AppError> {
        if dto.on_target_min < 0
            || dto.on_target_min >= dto.above_target_min
            || dto.above_target_min > 100
        {
            return Err(AppError::bad_request("PERSIS_TARGETS_INVALID"));
        }
        let mut subject_mapping = BTreeMap::new();
        for entry in dto.subject_mapping {
            let source = optional_text(entry.app_subject, "appSubject", MAX_NAME_LENGTH)?;
            subject_mapping.insert(persis_name(entry.persis_name)?, source);
        }
        let mut band_descriptions = BTreeMap::new();
        for entry in dto.band_descriptions {
            let texts = band_texts(entry.descriptions)?;
            band_descriptions.insert(persis_name(entry.persis_name)?, texts);
        }
        Ok(Self {
            subject_mapping,
            band_descriptions,
            above_target_min: dto.above_target_min,
            on_target_min: dto.on_target_min,
        })
    }
}

fn persis_name(raw: String) -> Result<String, AppError> {
    optional_text(Some(raw), "persisName", MAX_NAME_LENGTH)?
        .ok_or_else(|| AppError::bad_request("INVALID_REQUEST").with("field", "persisName"))
}

fn band_texts(raw: Vec<String>) -> Result<Vec<String>, AppError> {
    let mut texts = Vec::with_capacity(BAND_COUNT);
    for text in raw {
        texts.extend(optional_text(
            Some(text),
            "descriptions",
            MAX_DESCRIPTION_LENGTH,
        )?);
    }
    if texts.len() != BAND_COUNT {
        return Err(AppError::bad_request("PERSIS_BANDS_INCOMPLETE"));
    }
    Ok(texts)
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersisPackageUploadForm {
    #[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum PersisSubjectState {
    Ready,
    Incomplete,
    Unmapped,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersisSubjectStatusDto {
    pub persis_name: String,
    pub source_subject: Option<String>,
    pub teacher: Option<String>,
    pub scored: usize,
    pub total: usize,
    pub state: PersisSubjectState,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersisProgramStatusDto {
    pub name: String,
    pub counts: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersisPackageInfoDto {
    pub package_code: String,
    pub uploaded_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersisClassStatusDto {
    pub package: Option<PersisPackageInfoDto>,
    pub subjects: Vec<PersisSubjectStatusDto>,
    pub programs: Vec<PersisProgramStatusDto>,
}
