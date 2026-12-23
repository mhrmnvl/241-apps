use async_trait::async_trait;
use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::http_helpers::post_ids_chunked;

const PERSONAL_DATA_BATCH_LIMIT: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentPersonalDataParty {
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
pub struct StudentPersonalDataSummary {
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
    pub father: Option<StudentPersonalDataParty>,
    #[serde(default)]
    pub mother: Option<StudentPersonalDataParty>,
    #[serde(default)]
    pub guardian: Option<StudentPersonalDataParty>,
    #[serde(default)]
    pub parent_contacts: Vec<ParentContactDto>,
}

#[async_trait]
pub trait StudentIdentityPort: Send + Sync {
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn find_personal_data(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataSummary>, AppError>;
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

    async fn find_personal_data(
        &self,
        ids: &[Uuid],
    ) -> Result<Vec<StudentPersonalDataSummary>, AppError> {
        post_ids_chunked(
            &self.client,
            &self.base_url,
            "/students/personal-data/by-ids",
            ids,
            PERSONAL_DATA_BATCH_LIMIT,
        )
        .await
    }
}
