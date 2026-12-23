use std::fmt::Write;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

const STUDENT_BATCH_LIMIT: usize = 500;

#[derive(Debug, Clone, Default)]
pub struct StudentSearchQuery {
    pub search: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentSearchRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    #[serde(default)]
    pub nisn: Option<String>,
    pub status: String,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub grade_name: Option<String>,
    #[serde(default)]
    pub full_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentDirectoryRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    #[serde(default)]
    pub nisn: String,
    #[serde(default)]
    pub active_classroom_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentBasicRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentPersonalDataPartyRef {
    pub name: String,
    #[serde(default)]
    pub occupation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentPersonalDataRef {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub father: Option<StudentPersonalDataPartyRef>,
    #[serde(default)]
    pub mother: Option<StudentPersonalDataPartyRef>,
    #[serde(default)]
    pub guardian: Option<StudentPersonalDataPartyRef>,
}

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn search(&self, query: StudentSearchQuery) -> Result<Vec<StudentSearchRef>, AppError>;
    async fn list_active_directory(&self) -> Result<Vec<StudentDirectoryRef>, AppError>;
    async fn by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentBasicRef>, AppError>;
    async fn personal_data_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataRef>, AppError>;
}

pub struct HttpStudentLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpStudentLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }

    async fn post_by_ids<T: DeserializeOwned>(
        &self,
        path: &str,
        ids: &[Uuid],
    ) -> Result<Vec<T>, AppError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut results = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(STUDENT_BATCH_LIMIT) {
            let batch: Vec<T> = self
                .client
                .post_data(&self.base_url, path, &IdsRequest { ids: chunk })
                .await?;
            results.extend(batch);
        }
        Ok(results)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct IdsRequest<'a> {
    ids: &'a [Uuid],
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn search(&self, query: StudentSearchQuery) -> Result<Vec<StudentSearchRef>, AppError> {
        let mut params = Vec::new();
        if let Some(search) = query.search.filter(|value| !value.trim().is_empty()) {
            params.push(format!("search={}", url_encode(search.trim())));
        }
        if let Some(limit) = query.limit {
            params.push(format!("limit={limit}"));
        }
        let path = if params.is_empty() {
            "/students/internal/search".to_owned()
        } else {
            format!("/students/internal/search?{}", params.join("&"))
        };
        self.client.get_data(&self.base_url, &path).await
    }

    async fn list_active_directory(&self) -> Result<Vec<StudentDirectoryRef>, AppError> {
        self.client
            .get_data(&self.base_url, "/students/directory?status=ACTIVE")
            .await
    }

    async fn by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentBasicRef>, AppError> {
        self.post_by_ids("/students/by-ids", ids).await
    }

    async fn personal_data_by_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataRef>, AppError> {
        self.post_by_ids("/students/personal-data/by-ids", ids)
            .await
    }
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}
