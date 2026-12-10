use async_trait::async_trait;
use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::platform::option_lists::{OptionListKey, OptionRef};
use crate::platform::{dedup_uuids, normalize_base_url};
use crate::shared::http_utils::parse_flexible_date;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedRef {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradeRef {
    pub id: Uuid,
    pub level: i32,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcademicTimeline {
    pub year_id: Uuid,
    #[serde(default)]
    pub year_name: Option<String>,
    #[serde(default)]
    pub start_date: Option<NaiveDate>,
    #[serde(default)]
    pub end_date: Option<NaiveDate>,
}

#[derive(Serialize)]
struct IdsRequest<'a> {
    ids: &'a [Uuid],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SemesterWire {
    sequence: i32,
    #[serde(default)]
    academic_year_name: Option<String>,
    #[serde(default)]
    start_date: Option<String>,
    #[serde(default)]
    end_date: Option<String>,
}

struct ParsedSemester {
    sequence: i32,
    academic_year_name: Option<String>,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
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
    client: ServiceClient,
    academic_url: String,
    identity_url: String,
}

impl HttpReferenceLookup {
    pub fn new(
        client: ServiceClient,
        academic_url: impl Into<String>,
        identity_url: impl Into<String>,
    ) -> Self {
        Self {
            client,
            academic_url: normalize_base_url(&academic_url.into()),
            identity_url: normalize_base_url(&identity_url.into()),
        }
    }

    async fn post_ids<T: DeserializeOwned>(
        &self,
        base_url: &str,
        path: &str,
        ids: &[Uuid],
    ) -> Result<Vec<T>, AppError> {
        let unique = dedup_uuids(ids);
        if unique.is_empty() {
            return Ok(Vec::new());
        }
        self.client
            .post_data(base_url, path, &IdsRequest { ids: &unique })
            .await
    }
}

fn parse_optional_semester_date(raw: Option<&str>) -> Result<Option<NaiveDate>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    parse_flexible_date(trimmed)
        .map(Some)
        .map_err(|_| AppError::service_unavailable("Respons layanan akademik tidak valid"))
}

fn parse_semester_wire(row: SemesterWire) -> Result<ParsedSemester, AppError> {
    Ok(ParsedSemester {
        sequence: row.sequence,
        academic_year_name: row.academic_year_name,
        start_date: parse_optional_semester_date(row.start_date.as_deref())?,
        end_date: parse_optional_semester_date(row.end_date.as_deref())?,
    })
}

#[async_trait]
impl ReferenceLookupPort for HttpReferenceLookup {
    async fn list_academic_years(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        self.post_ids(&self.academic_url, "/academic-years/by-ids", ids)
            .await
    }

    async fn first_semester_of(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Option<AcademicTimeline>, AppError> {
        let path = format!("/semesters/by-academic-year/{academic_year_id}");
        let rows: Vec<SemesterWire> = self.client.get_data(&self.academic_url, &path).await?;
        let parsed = rows
            .into_iter()
            .map(parse_semester_wire)
            .collect::<Result<Vec<_>, _>>()?;
        let Some(first) = parsed.into_iter().min_by_key(|row| row.sequence) else {
            return Ok(None);
        };
        Ok(Some(AcademicTimeline {
            year_id: academic_year_id,
            year_name: first.academic_year_name,
            start_date: first.start_date,
            end_date: first.end_date,
        }))
    }

    async fn list_occupations(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        self.post_ids(&self.academic_url, "/occupations/by-ids", ids)
            .await
    }

    async fn list_educations(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        self.post_ids(&self.academic_url, "/educations/by-ids", ids)
            .await
    }

    async fn list_religions(&self, ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        self.post_ids(&self.identity_url, "/religions/by-ids", ids)
            .await
    }

    async fn active_religions(&self) -> Result<Vec<OptionRef>, AppError> {
        self.client
            .get_data(&self.identity_url, "/religions/active")
            .await
    }

    async fn active_grades(&self) -> Result<Vec<GradeRef>, AppError> {
        self.client
            .get_data(&self.academic_url, "/grades/active")
            .await
    }

    async fn list_grades(&self, ids: &[Uuid]) -> Result<Vec<GradeRef>, AppError> {
        self.post_ids(&self.academic_url, "/grades/by-ids", ids)
            .await
    }

    async fn active_options(&self, key: OptionListKey) -> Result<Vec<OptionRef>, AppError> {
        let path = format!("/{}/active", key.slug());
        self.client.get_data(&self.academic_url, &path).await
    }

    async fn options_by_ids(
        &self,
        key: OptionListKey,
        ids: &[Uuid],
    ) -> Result<Vec<OptionRef>, AppError> {
        let path = format!("/{}/by-ids", key.slug());
        self.post_ids(&self.academic_url, &path, ids).await
    }
}
