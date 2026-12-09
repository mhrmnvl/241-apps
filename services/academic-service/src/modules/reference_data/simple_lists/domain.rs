use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MAX_NAME_CHARS: usize = 100;
pub(crate) const MAX_BY_IDS: usize = 200;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SimpleListItemDto {
    pub id: Uuid,
    pub name: String,
    pub sort_order: i32,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SimpleListSummaryDto {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateSimpleListRequest {
    pub name: String,
    pub sort_order: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateSimpleListRequest {
    pub name: Option<String>,
    pub sort_order: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SimpleListIdsRequest {
    pub ids: Vec<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedSimpleList {
    pub items: Vec<SimpleListItemDto>,
    pub total: i64,
}

fn validate_name(raw: &str, label: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("Nama {label} wajib diisi")));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::bad_request(format!(
            "Nama {label} maksimal {MAX_NAME_CHARS} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

fn validate_sort_order(sort_order: i32) -> Result<i32, AppError> {
    if sort_order < 0 {
        return Err(AppError::bad_request("Urutan tidak boleh kurang dari 0"));
    }
    Ok(sort_order)
}

pub(crate) fn validate_ids_batch(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_BY_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_BY_IDS} ID per permintaan"
        )));
    }
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    Ok(unique)
}

impl CreateSimpleListRequest {
    pub(crate) fn validate(mut self, label: &str) -> Result<Self, AppError> {
        self.name = validate_name(&self.name, label)?;
        self.sort_order = Some(validate_sort_order(self.sort_order.unwrap_or(0))?);
        self.is_active = Some(self.is_active.unwrap_or(true));
        Ok(self)
    }
}

impl UpdateSimpleListRequest {
    pub(crate) fn validate(mut self, label: &str) -> Result<Self, AppError> {
        if let Some(raw) = self.name {
            self.name = Some(validate_name(&raw, label)?);
        }
        self.sort_order = self.sort_order.map(validate_sort_order).transpose()?;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_name_sort_order_and_ids_batch() -> TestResult {
        let created = CreateSimpleListRequest {
            name: "  PNS  ".to_owned(),
            sort_order: None,
            is_active: None,
        }
        .validate("Occupation")?;
        assert_eq!(created.name, "PNS");
        assert_eq!(created.sort_order, Some(0));
        assert_eq!(created.is_active, Some(true));

        let blank = CreateSimpleListRequest {
            name: "   ".to_owned(),
            sort_order: Some(0),
            is_active: Some(true),
        };
        assert_eq!(
            blank.validate("Occupation").err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let neg = UpdateSimpleListRequest {
            name: Some("a".repeat(100)),
            sort_order: Some(-1),
            is_active: None,
        };
        assert_eq!(
            neg.validate("Occupation").err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let too_long = UpdateSimpleListRequest {
            name: Some("a".repeat(101)),
            sort_order: None,
            is_active: None,
        };
        assert_eq!(
            too_long
                .validate("Occupation")
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let id = Uuid::new_v4();
        assert_eq!(validate_ids_batch(&[id, id])?, vec![id]);
        let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_ids_batch(&too_many).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
