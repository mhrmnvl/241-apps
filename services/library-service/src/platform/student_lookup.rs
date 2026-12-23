use std::fmt::Write;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentByUser {
    pub student_id: Uuid,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentSearchRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub status: String,
    #[serde(default, alias = "name")]
    pub full_name: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ClassroomStudentRef {
    pub student_id: Uuid,
    pub user_id: Uuid,
    pub nis: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct StudentSearchQuery {
    pub search: Option<String>,
    pub limit: Option<u32>,
}

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<StudentByUser>, AppError>;
    async fn search(&self, query: StudentSearchQuery) -> Result<Vec<StudentSearchRef>, AppError>;
    async fn list_active_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<ClassroomStudentRef>, AppError>;
}

pub struct HttpStudentLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpStudentLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ByUserWire {
    student_id: Option<Uuid>,
    status: Option<String>,
}

#[derive(Deserialize)]
struct EnrollmentWire {
    #[serde(rename = "studentId")]
    id: Uuid,
    #[serde(rename = "studentUserId")]
    user_id: Option<Uuid>,
    #[serde(rename = "studentNis")]
    nis: Option<String>,
    #[serde(rename = "studentName")]
    name: Option<String>,
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<StudentByUser>, AppError> {
        let path = format!("/students/by-user/{user_id}");
        let wire: ByUserWire = self.client.get_data(&self.base_url, &path).await?;
        let Some(student_id) = wire.student_id else {
            return Ok(None);
        };
        let status = wire.status.unwrap_or_else(|| "ACTIVE".to_owned());
        Ok(Some(StudentByUser { student_id, status }))
    }

    async fn search(&self, query: StudentSearchQuery) -> Result<Vec<StudentSearchRef>, AppError> {
        let mut params = Vec::new();
        if let Some(search) = query.search.filter(|value| !value.trim().is_empty()) {
            params.push(format!("search={}", url_encode(search.trim())));
        }
        if let Some(limit) = query.limit {
            params.push(format!("limit={limit}"));
        }
        let path = if params.is_empty() {
            "/students/options".to_owned()
        } else {
            format!("/students/options?{}", params.join("&"))
        };
        self.client.get_data(&self.base_url, &path).await
    }

    async fn list_active_by_classroom(
        &self,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<Vec<ClassroomStudentRef>, AppError> {
        let path =
            format!("/student-enrollments/by-classroom/{classroom_id}?semesterId={semester_id}");
        let rows: Vec<EnrollmentWire> = self.client.get_data(&self.base_url, &path).await?;
        let mut result = Vec::with_capacity(rows.len());
        for row in rows {
            if let Some(user_id) = row.user_id {
                result.push(ClassroomStudentRef {
                    student_id: row.id,
                    user_id,
                    nis: row.nis,
                    name: row.name,
                });
            }
        }
        Ok(result)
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
