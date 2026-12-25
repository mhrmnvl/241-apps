use platform_core::error::AppError;
use platform_core::gender::UserGender;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::clients::identity_lookup::SchoolProfileRef;

const MAX_LOOKUP_SEARCH_CHARS: usize = 100;
const DEFAULT_LOOKUP_LIMIT: usize = 50;
const MIN_LOOKUP_LIMIT: usize = 1;
const MAX_LOOKUP_LIMIT: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LookupContext {
    pub active_academic_year_name: Option<String>,
    pub school_profile: Option<SchoolProfileRef>,
    pub degraded: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LookupMeta {
    pub degraded: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LookupListResponse<T> {
    pub status_code: u16,
    pub message: String,
    pub data: Vec<T>,
    pub meta: LookupMeta,
}

impl<T> LookupListResponse<T> {
    pub fn ok(data: Vec<T>, degraded: bool) -> Self {
        Self {
            status_code: 200,
            message: "Success".to_owned(),
            data,
            meta: LookupMeta { degraded },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentLookupItem {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub nis: String,
    pub nisn: String,
    #[schema(value_type = Option<UserGender>)]
    pub gender: Option<String>,
    pub birth_place: Option<String>,
    #[schema(format = Date)]
    pub birth_date: Option<String>,
    pub classroom_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeLookupItem {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub nip: Option<String>,
    pub positions: Vec<String>,
}

pub(crate) fn normalize_lookup_search(
    search: Option<String>,
    limit: Option<usize>,
) -> Result<(Option<String>, usize), AppError> {
    let normalized_search = match search {
        None => None,
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                None
            } else if trimmed.chars().count() > MAX_LOOKUP_SEARCH_CHARS {
                return Err(
                    AppError::bad_request("SEARCH_TOO_LONG").with("max", MAX_LOOKUP_SEARCH_CHARS)
                );
            } else {
                Some(trimmed.to_lowercase())
            }
        }
    };
    let clamped_limit = limit
        .unwrap_or(DEFAULT_LOOKUP_LIMIT)
        .clamp(MIN_LOOKUP_LIMIT, MAX_LOOKUP_LIMIT);
    Ok((normalized_search, clamped_limit))
}
