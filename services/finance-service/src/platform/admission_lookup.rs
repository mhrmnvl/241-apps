use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::ids::dedup_uuids;
use platform_core::pagination::NormalizedPagination;
use platform_core::service_client::{Page, ServiceClient};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::{build_path_with_query, normalize_optional_url};

const ADMISSION_BATCH_LIMIT: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdmissionStatusFilter {
    Draft,
    Submitted,
    RevisionNeeded,
    Verified,
    Accepted,
    Enrolling,
    Rejected,
    Enrolled,
}

impl AdmissionStatusFilter {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Submitted => "SUBMITTED",
            Self::RevisionNeeded => "REVISION_NEEDED",
            Self::Verified => "VERIFIED",
            Self::Accepted => "ACCEPTED",
            Self::Enrolling => "ENROLLING",
            Self::Rejected => "REJECTED",
            Self::Enrolled => "ENROLLED",
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct AdmissionSearchQuery {
    pub search: Option<String>,
    pub status: Option<AdmissionStatusFilter>,
    pub wave_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdmissionApplicationRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub registration_number: String,
    pub full_name: String,
    pub status: AdmissionStatusFilter,
    pub wave_id: Uuid,
    #[serde(default)]
    pub wave_name: Option<String>,
    #[serde(default)]
    pub target_grade_id: Option<Uuid>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ByUsersRequest<'a> {
    user_ids: &'a [Uuid],
}

#[async_trait]
pub trait AdmissionLookupPort: Send + Sync {
    async fn list_applications(
        &self,
        query: &AdmissionSearchQuery,
        page: NormalizedPagination,
    ) -> Result<Page<AdmissionApplicationRef>, AppError>;
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<Vec<AdmissionApplicationRef>, AppError>;
}

pub struct HttpAdmissionLookup {
    client: ServiceClient,
    base_url: Option<String>,
}

impl HttpAdmissionLookup {
    pub fn new(client: ServiceClient, base_url: Option<String>) -> Self {
        Self {
            client,
            base_url: normalize_optional_url(base_url),
        }
    }

    fn require_base_url(&self) -> Result<&str, AppError> {
        self.base_url
            .as_deref()
            .ok_or_else(|| AppError::service_unavailable("ADMISSION_SERVICE_NOT_CONFIGURED"))
    }
}

#[async_trait]
impl AdmissionLookupPort for HttpAdmissionLookup {
    async fn list_applications(
        &self,
        query: &AdmissionSearchQuery,
        page: NormalizedPagination,
    ) -> Result<Page<AdmissionApplicationRef>, AppError> {
        let base_url = self.require_base_url()?;
        let mut params = Vec::new();
        if let Some(search) = query.search.as_deref().filter(|s| !s.is_empty()) {
            params.push(("search", search.to_owned()));
        }
        if let Some(status) = query.status {
            params.push(("status", status.as_str().to_owned()));
        }
        if let Some(wave_id) = query.wave_id {
            params.push(("waveId", wave_id.to_string()));
        }
        let path = build_path_with_query("/admissions/internal/applications", &params);
        self.client
            .get_page(base_url, &path, page.page, page.limit)
            .await
    }

    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<Vec<AdmissionApplicationRef>, AppError> {
        let unique = dedup_uuids(user_ids.iter().copied());
        if unique.is_empty() {
            return Ok(Vec::new());
        }
        let base_url = self.require_base_url()?;
        let mut results = Vec::with_capacity(unique.len());
        for chunk in unique.chunks(ADMISSION_BATCH_LIMIT) {
            let batch: Vec<AdmissionApplicationRef> = self
                .client
                .post_data(
                    base_url,
                    "/admissions/internal/applications/by-users",
                    &ByUsersRequest { user_ids: chunk },
                )
                .await?;
            results.extend(batch);
        }
        Ok(results)
    }
}
