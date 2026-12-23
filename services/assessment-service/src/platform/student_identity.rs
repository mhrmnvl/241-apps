use async_trait::async_trait;
use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::http_helpers::post_ids_chunked;

const BIODATA_BATCH_LIMIT: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentBiodataParty {
    pub name: String,
    #[serde(default)]
    pub occupation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParentContactDto {
    pub relation: String,
    pub name: String,
    pub phone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentBiodataSummary {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub child_order: Option<i32>,
    #[serde(default)]
    pub family_status: Option<String>,
    #[serde(default)]
    pub previous_school_name: Option<String>,
    #[serde(default)]
    pub admitted_at: Option<Date>,
    #[serde(default)]
    pub admitted_grade_name: Option<String>,
    #[serde(default)]
    pub father: Option<StudentBiodataParty>,
    #[serde(default)]
    pub mother: Option<StudentBiodataParty>,
    #[serde(default)]
    pub guardian: Option<StudentBiodataParty>,
    #[serde(default)]
    pub parent_contacts: Vec<ParentContactDto>,
}

#[async_trait]
pub trait StudentIdentityPort: Send + Sync {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn find_biodata_by_student_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentBiodataSummary>, AppError>;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StudentByUserWire {
    student_id: Option<Uuid>,
}

pub struct HttpStudentIdentity {
    client: ServiceClient,
    base_url: String,
}

impl HttpStudentIdentity {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }
}

#[async_trait]
impl StudentIdentityPort for HttpStudentIdentity {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let resp: StudentByUserWire = self
            .client
            .get_data(&self.base_url, &format!("/students/by-user/{user_id}"))
            .await?;
        Ok(resp.student_id)
    }

    async fn find_biodata_by_student_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentBiodataSummary>, AppError> {
        post_ids_chunked(
            &self.client,
            &self.base_url,
            "/students/biodata/by-ids",
            ids,
            BIODATA_BATCH_LIMIT,
        )
        .await
    }
}
