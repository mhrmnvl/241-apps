use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::ids::dedup_uuids;
use platform_core::pagination::NormalizedPagination;
use platform_core::service_client::{Page, ServiceClient};
use serde_json::json;
use uuid::Uuid;

use crate::platform::build_path_with_query;
use crate::platform::identity_lookup::IdentityLookupPort;
pub use crate::platform::student_types::{
    EnrollmentSearchQuery, StudentEnrollmentRef, StudentLookupRef, StudentSearchQuery,
    StudentStatusFilter,
};

const STUDENT_BATCH_LIMIT: usize = 200;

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
    async fn find_by_user_ids(&self, user_ids: &[Uuid]) -> Result<Vec<StudentLookupRef>, AppError>;
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<StudentLookupRef>, AppError> {
        Ok(self.find_by_user_ids(&[user_id]).await?.pop())
    }
    async fn search_enrollments(
        &self,
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<StudentEnrollmentRef>, AppError>;
}

pub async fn find_students_fail_soft(
    lookup: &dyn StudentLookupPort,
    user_ids: &[Uuid],
) -> HashMap<Uuid, StudentLookupRef> {
    match lookup.find_by_user_ids(user_ids).await {
        Ok(rows) => rows.into_iter().map(|row| (row.user_id, row)).collect(),
        Err(err) => {
            tracing::warn!(error = %err, "students are shown without their names");
            HashMap::new()
        }
    }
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

    async fn find_by_user_ids(&self, user_ids: &[Uuid]) -> Result<Vec<StudentLookupRef>, AppError> {
        let mut rows = Vec::with_capacity(user_ids.len());
        for chunk in dedup_uuids(user_ids.iter().copied()).chunks(STUDENT_BATCH_LIMIT) {
            let batch: Vec<StudentLookupRef> = self
                .client
                .post_data(
                    &self.base_url,
                    "/students/by-user-ids",
                    &json!({ "userIds": chunk }),
                )
                .await?;
            rows.extend(batch);
        }
        self.fill_names(&mut rows).await?;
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
