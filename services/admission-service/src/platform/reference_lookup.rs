use async_trait::async_trait;
use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use service_clients::academic::AcademicClient;
pub use service_clients::academic::GradeSummary as GradeRef;
use service_clients::identity::IdentityClient;
use uuid::Uuid;

use crate::platform::option_lists::{OptionListKey, OptionRef};
use crate::shared::http_utils::require_date;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedRef {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcademicTimeline {
    pub year_id: Uuid,
    #[serde(default)]
    pub year_name: Option<String>,
    #[serde(default)]
    pub start_date: Option<Date>,
    #[serde(default)]
    pub end_date: Option<Date>,
}

#[async_trait]
pub trait ReferenceLookupPort: Send + Sync {
    async fn list_academic_years(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError>;
    async fn first_semester_of(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Option<AcademicTimeline>, AppError>;
    async fn list_occupations(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError>;
    async fn list_educations(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError>;
    async fn list_religions(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError>;
    async fn active_religions(&self) -> Result<Vec<OptionRef>, AppError>;
    async fn active_grades(&self) -> Result<Vec<GradeRef>, AppError>;
    async fn list_grades(&self, ids: &[Uuid]) -> Result<Vec<GradeRef>, AppError>;
    async fn active_options(&self, key: OptionListKey) -> Result<Vec<OptionRef>, AppError>;
    async fn options_by_ids(
        &self,
        key: OptionListKey,
        ids: &[Uuid],
    ) -> Result<Vec<OptionRef>, AppError>;
}

pub struct HttpReferenceLookup {
    academic: AcademicClient,
    identity: IdentityClient,
}

impl HttpReferenceLookup {
    pub fn new(
        client: ServiceClient,
        academic_url: impl Into<String>,
        identity_url: impl Into<String>,
    ) -> Self {
        Self {
            academic: AcademicClient::new(client.clone(), academic_url),
            identity: IdentityClient::new(client, identity_url),
        }
    }
}

fn semester_date(raw: Option<&str>) -> Result<Option<Date>, AppError> {
    let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    require_date(raw)
        .map(Some)
        .map_err(|_| AppError::service_unavailable("UPSTREAM_UNREADABLE"))
}

fn named(options: Vec<OptionRef>) -> Vec<NamedRef> {
    options
        .into_iter()
        .map(|option| NamedRef {
            id: option.id,
            name: option.name,
        })
        .collect()
}

#[async_trait]
impl ReferenceLookupPort for HttpReferenceLookup {
    async fn list_academic_years(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        let years = self.academic.academic_years_by_ids(ids).await?;
        Ok(years
            .into_iter()
            .map(|year| NamedRef {
                id: year.id,
                name: year.name,
            })
            .collect())
    }

    async fn first_semester_of(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Option<AcademicTimeline>, AppError> {
        let semesters = self.academic.semesters_of_year(academic_year_id).await?;
        let Some(first) = semesters.into_iter().min_by_key(|row| row.sequence) else {
            return Ok(None);
        };
        Ok(Some(AcademicTimeline {
            year_id: academic_year_id,
            start_date: semester_date(first.start_date.as_deref())?,
            end_date: semester_date(first.end_date.as_deref())?,
            year_name: first.academic_year_name,
        }))
    }

    async fn list_occupations(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        let found = self.academic.options_by_ids("occupations", ids).await?;
        Ok(named(found))
    }

    async fn list_educations(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        let found = self.academic.options_by_ids("educations", ids).await?;
        Ok(named(found))
    }

    async fn list_religions(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(named(self.identity.religions_by_ids(ids).await?))
    }

    async fn active_religions(&self) -> Result<Vec<OptionRef>, AppError> {
        self.identity.active_religions().await
    }

    async fn active_grades(&self) -> Result<Vec<GradeRef>, AppError> {
        self.academic.active_grades().await
    }

    async fn list_grades(&self, ids: &[Uuid]) -> Result<Vec<GradeRef>, AppError> {
        self.academic.grades_by_ids(ids).await
    }

    async fn active_options(&self, key: OptionListKey) -> Result<Vec<OptionRef>, AppError> {
        self.academic.active_options(key.slug()).await
    }

    async fn options_by_ids(
        &self,
        key: OptionListKey,
        ids: &[Uuid],
    ) -> Result<Vec<OptionRef>, AppError> {
        self.academic.options_by_ids(key.slug(), ids).await
    }
}
