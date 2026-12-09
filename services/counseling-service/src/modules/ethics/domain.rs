use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

const MAX_CODE_CHARS: usize = 40;
const MAX_ARTICLE_CHARS: usize = 80;
const MAX_TITLE_CHARS: usize = 200;
const MAX_SANCTION_CHARS: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum EthicsSeverity {
    Light,
    Moderate,
    Severe,
}

impl EthicsSeverity {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::Light => "LIGHT",
            Self::Moderate => "MODERATE",
            Self::Severe => "SEVERE",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "LIGHT" => Ok(Self::Light),
            "MODERATE" => Ok(Self::Moderate),
            "SEVERE" => Ok(Self::Severe),
            _ => Err(AppError::internal(format!(
                "invalid ethics severity: {raw}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum EthicsSortBy {
    #[default]
    SortOrder,
    Code,
    Severity,
    Points,
    CreatedAt,
}

impl EthicsSortBy {
    pub(crate) fn as_sql_column(self) -> &'static str {
        match self {
            Self::SortOrder => "sort_order",
            Self::Code => "code",
            Self::Severity => "severity",
            Self::Points => "points",
            Self::CreatedAt => "created_at",
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EthicsRule {
    pub id: Uuid,
    pub code: String,
    pub article: String,
    pub title: String,
    pub description: String,
    pub severity: EthicsSeverity,
    pub points: i32,
    pub default_sanction: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateEthicsRuleInput {
    pub code: String,
    pub article: String,
    pub title: String,
    pub description: String,
    pub severity: EthicsSeverity,
    pub points: Option<i32>,
    pub default_sanction: Option<String>,
    pub is_active: Option<bool>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateEthicsRuleInput {
    pub code: Option<String>,
    pub article: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub severity: Option<EthicsSeverity>,
    pub points: Option<i32>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub default_sanction: PatchField<String>,
    pub is_active: Option<bool>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone)]
pub(crate) struct ListEthicsFilter {
    pub severity: Option<EthicsSeverity>,
    pub is_active: Option<bool>,
    pub search: Option<String>,
    pub sort_by: EthicsSortBy,
    pub sort_order: SortOrder,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedEthicsRules {
    pub items: Vec<EthicsRule>,
    pub total: i64,
}

fn check_max_chars(value: &str, label: &str, max_chars: Option<usize>) -> Result<(), AppError> {
    if let Some(limit) = max_chars
        && value.chars().count() > limit
    {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {limit} karakter"
        )));
    }
    Ok(())
}

fn require_trimmed_text(
    raw: &str,
    label: &str,
    max_chars: Option<usize>,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    check_max_chars(trimmed, label, max_chars)?;
    Ok(trimmed.to_owned())
}

fn validate_points(points: i32) -> Result<i32, AppError> {
    if points < 0 {
        return Err(AppError::bad_request(
            "Poin pelanggaran tidak boleh negatif",
        ));
    }
    Ok(points)
}

impl CreateEthicsRuleInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.code = require_trimmed_text(&self.code, "Kode aturan", Some(MAX_CODE_CHARS))?;
        self.article =
            require_trimmed_text(&self.article, "Pasal aturan", Some(MAX_ARTICLE_CHARS))?;
        self.title = require_trimmed_text(&self.title, "Judul aturan", Some(MAX_TITLE_CHARS))?;
        self.description = require_trimmed_text(&self.description, "Deskripsi aturan", None)?;
        self.points = Some(validate_points(self.points.unwrap_or(0))?);
        self.default_sanction = self
            .default_sanction
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        if let Some(ref sanction) = self.default_sanction {
            check_max_chars(sanction, "Sanksi bawaan", Some(MAX_SANCTION_CHARS))?;
        }
        self.is_active = Some(self.is_active.unwrap_or(true));
        self.sort_order = Some(self.sort_order.unwrap_or(0));
        Ok(self)
    }
}

impl UpdateEthicsRuleInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.code {
            self.code = Some(require_trimmed_text(
                &raw,
                "Kode aturan",
                Some(MAX_CODE_CHARS),
            )?);
        }
        if let Some(raw) = self.article {
            self.article = Some(require_trimmed_text(
                &raw,
                "Pasal aturan",
                Some(MAX_ARTICLE_CHARS),
            )?);
        }
        if let Some(raw) = self.title {
            self.title = Some(require_trimmed_text(
                &raw,
                "Judul aturan",
                Some(MAX_TITLE_CHARS),
            )?);
        }
        if let Some(raw) = self.description {
            self.description = Some(require_trimmed_text(&raw, "Deskripsi aturan", None)?);
        }
        self.points = self.points.map(validate_points).transpose()?;
        self.default_sanction = self.default_sanction.normalize();
        if let PatchField::Set(ref sanction) = self.default_sanction {
            check_max_chars(sanction, "Sanksi bawaan", Some(MAX_SANCTION_CHARS))?;
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn valid_create_input() -> CreateEthicsRuleInput {
        CreateEthicsRuleInput {
            code: "  ET-01 ".to_owned(),
            article: " Pasal 1 ".to_owned(),
            title: "  Terlambat Apel  ".to_owned(),
            description: " Datang terlambat tanpa izin ".to_owned(),
            severity: EthicsSeverity::Light,
            points: Some(5),
            default_sanction: Some("  Teguran lisan  ".to_owned()),
            is_active: None,
            sort_order: None,
        }
    }

    #[test]
    fn create_rejects_blank_required_fields_and_negative_points() {
        for field in ["code", "article", "title", "description"] {
            let mut input = valid_create_input();
            match field {
                "code" => input.code = "   ".to_owned(),
                "article" => input.article = String::new(),
                "title" => input.title = " \t ".to_owned(),
                "description" => input.description = "   ".to_owned(),
                _ => {}
            }
            let err = input.validate().err().map(|e| e.status_code());
            assert_eq!(
                err,
                Some(StatusCode::BAD_REQUEST),
                "field {field} should be 400"
            );
        }

        let mut neg = valid_create_input();
        neg.points = Some(-1);
        assert_eq!(
            neg.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
    }

    #[test]
    fn create_normalizes_trimmed_fields_and_defaults() -> TestResult {
        let out = valid_create_input().validate()?;
        assert_eq!(out.code, "ET-01");
        assert_eq!(out.article, "Pasal 1");
        assert_eq!(out.title, "Terlambat Apel");
        assert_eq!(out.description, "Datang terlambat tanpa izin");
        assert_eq!(out.points, Some(5));
        assert_eq!(out.default_sanction.as_deref(), Some("Teguran lisan"));
        assert_eq!(out.is_active, Some(true));
        assert_eq!(out.sort_order, Some(0));

        let blank_sanction = CreateEthicsRuleInput {
            default_sanction: Some("   ".to_owned()),
            points: None,
            is_active: Some(false),
            sort_order: Some(3),
            ..valid_create_input()
        }
        .validate()?;
        assert!(blank_sanction.default_sanction.is_none());
        assert_eq!(blank_sanction.points, Some(0));
        assert_eq!(blank_sanction.is_active, Some(false));
        assert_eq!(blank_sanction.sort_order, Some(3));
        Ok(())
    }

    #[test]
    fn update_rejects_blank_fields_negative_points_and_normalizes_patch() -> TestResult {
        let blank_code = UpdateEthicsRuleInput {
            code: Some("   ".to_owned()),
            ..UpdateEthicsRuleInput::default()
        };
        assert_eq!(
            blank_code.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let neg_points = UpdateEthicsRuleInput {
            points: Some(-5),
            ..UpdateEthicsRuleInput::default()
        };
        assert_eq!(
            neg_points.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let cleared = UpdateEthicsRuleInput {
            title: Some("  Judul Baru ".to_owned()),
            default_sanction: PatchField::Set("   ".to_owned()),
            ..UpdateEthicsRuleInput::default()
        }
        .validate()?;
        assert_eq!(cleared.title.as_deref(), Some("Judul Baru"));
        assert_eq!(cleared.default_sanction, PatchField::Clear);
        Ok(())
    }
}
