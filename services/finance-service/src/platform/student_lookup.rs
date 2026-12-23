use platform_core::ids::dedup_uuids;
use std::sync::Arc;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::service_client::{Page, ServiceClient};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::platform::build_path_with_query;
use crate::platform::identity_lookup::IdentityLookupPort;
pub use crate::platform::student_types::{
    EnrollmentSearchQuery, StudentEnrollmentRef, StudentLookupRef, StudentRef, StudentSearchQuery,
    StudentStatusFilter,
};

const STUDENT_BATCH_LIMIT: usize = 500;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StudentByUserDto {
    #[serde(default)]
    student_id: Option<Uuid>,
}

#[derive(Serialize)]
struct StudentIdsRequest<'a> {
    ids: &'a [Uuid],
}

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn search_students(
        &self,
        query: &StudentSearchQuery,
    ) -> Result<Vec<StudentLookupRef>, AppError>;
    async fn list_students(
        &self,
        query: &StudentSearchQuery,
        page: NormalizedPagination,
    ) -> Result<Page<StudentLookupRef>, AppError>;
    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError>;
    async fn search_enrollments(
        &self,
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<StudentEnrollmentRef>, AppError>;
}

pub struct HttpStudentLookup {
    client: ServiceClient,
    base_url: String,
    identity_lookup: Arc<dyn IdentityLookupPort>,
}

impl HttpStudentLookup {
    pub fn new(
        client: ServiceClient,
        base_url: impl Into<String>,
        identity_lookup: Arc<dyn IdentityLookupPort>,
    ) -> Self {
        Self {
            client,
            base_url: base_url.into(),
            identity_lookup,
        }
    }

    async fn fill_names(&self, rows: &mut [StudentLookupRef]) -> Result<(), AppError> {
        let missing: Vec<Uuid> = rows
            .iter()
            .filter(|row| row.full_name.is_none())
            .map(|row| row.user_id)
            .collect();
        if missing.is_empty() {
            return Ok(());
        }
        let names = self.identity_lookup.resolve_profiles(&missing).await?;
        for row in rows.iter_mut().filter(|row| row.full_name.is_none()) {
            row.full_name = names.get(&row.user_id).map(|p| p.name.clone());
        }
        Ok(())
    }
}

fn options_path(query: &StudentSearchQuery) -> String {
    let mut params = Vec::new();
    if let Some(search) = query.search.as_deref().filter(|s| !s.is_empty()) {
        params.push(("search", search.to_owned()));
    }
    if let Some(status) = query.status {
        params.push(("status", status.as_str().to_owned()));
    }
    if let Some(grade_id) = query.grade_id {
        params.push(("gradeId", grade_id.to_string()));
    }
    if let Some(classroom_id) = query.classroom_id {
        params.push(("classroomId", classroom_id.to_string()));
    }
    build_path_with_query("/students/options", &params)
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn search_students(
        &self,
        query: &StudentSearchQuery,
    ) -> Result<Vec<StudentLookupRef>, AppError> {
        let path = options_path(query);
        let mut rows = self.client.get_all(&self.base_url, &path).await?;
        self.fill_names(&mut rows).await?;
        Ok(rows)
    }

    async fn list_students(
        &self,
        query: &StudentSearchQuery,
        page: NormalizedPagination,
    ) -> Result<Page<StudentLookupRef>, AppError> {
        let mut found = self
            .client
            .get_page(&self.base_url, &options_path(query), page.page, page.limit)
            .await?;
        self.fill_names(&mut found.data).await?;
        Ok(found)
    }

    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let path = format!("/students/by-user/{user_id}");
        let resp: Option<StudentByUserDto> = self.client.get_data(&self.base_url, &path).await?;
        Ok(resp.and_then(|item| item.student_id))
    }

    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        let unique = dedup_uuids(ids.iter().copied());
        if unique.is_empty() {
            return Ok(Vec::new());
        }
        let mut rows = Vec::with_capacity(unique.len());
        for chunk in unique.chunks(STUDENT_BATCH_LIMIT) {
            let batch: Vec<StudentRef> = self
                .client
                .post_data(
                    &self.base_url,
                    "/students/by-ids",
                    &StudentIdsRequest { ids: chunk },
                )
                .await?;
            rows.extend(batch);
        }
        let user_ids: Vec<Uuid> = rows.iter().map(|r| r.user_id).collect();
        let names = self.identity_lookup.resolve_profiles(&user_ids).await?;
        for row in &mut rows {
            if row.full_name.is_none() {
                row.full_name = names.get(&row.user_id).map(|p| p.name.clone());
            }
        }
        Ok(rows)
    }

    async fn search_enrollments(
        &self,
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<StudentEnrollmentRef>, AppError> {
        if query.student_id.is_none() && query.classroom_id.is_none() && query.semester_id.is_none()
        {
            return Err(AppError::bad_request("PAYER_FILTER_REQUIRED"));
        }
        let mut rows: Vec<StudentEnrollmentRef> = self
            .client
            .post_data(&self.base_url, "/student-enrollments/search", query)
            .await?;
        let missing: Vec<Uuid> = rows
            .iter()
            .filter(|r| r.student_name.is_none())
            .filter_map(|r| r.student_user_id)
            .collect();
        if !missing.is_empty() {
            let names = self.identity_lookup.resolve_profiles(&missing).await?;
            for row in &mut rows {
                if row.student_name.is_none()
                    && let Some(uid) = row.student_user_id
                {
                    row.student_name = names.get(&uid).map(|p| p.name.clone());
                }
            }
        }
        Ok(rows)
    }
}
