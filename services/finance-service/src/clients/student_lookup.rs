use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::service_client::{Page, ServiceClient};
use service_clients::student::{StudentClient, StudentOption};
use uuid::Uuid;

use crate::clients::identity_lookup::IdentityLookupPort;
pub use crate::clients::student_types::{
    EnrollmentSearchQuery, StudentEnrollmentRef, StudentLookupRef, StudentSearchQuery,
    StudentStatusFilter,
};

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

pub(crate) async fn payer_ids_of_grade(
    students: &dyn StudentLookupPort,
    grade_id: Option<Uuid>,
) -> Result<Option<Vec<Uuid>>, AppError> {
    if grade_id.is_none() {
        return Ok(None);
    }
    let query = StudentSearchQuery {
        grade_id,
        ..StudentSearchQuery::default()
    };
    let rows = students.search_students(&query).await?;
    Ok(Some(rows.into_iter().map(|row| row.user_id).collect()))
}

pub struct HttpStudentLookup {
    students: StudentClient,
    identity_lookup: Arc<dyn IdentityLookupPort>,
}

impl HttpStudentLookup {
    pub fn new(
        client: ServiceClient,
        base_url: impl Into<String>,
        identity_lookup: Arc<dyn IdentityLookupPort>,
    ) -> Self {
        Self {
            students: StudentClient::new(client, base_url.into()),
            identity_lookup,
        }
    }

    async fn named(&self, rows: Vec<StudentOption>) -> Result<Vec<StudentLookupRef>, AppError> {
        let mut rows = rows
            .into_iter()
            .map(StudentLookupRef::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let missing: Vec<Uuid> = rows
            .iter()
            .filter(|row| row.full_name.is_none())
            .map(|row| row.user_id)
            .collect();
        if missing.is_empty() {
            return Ok(rows);
        }
        let names = self.identity_lookup.find_by_user_ids(&missing).await?;
        for row in rows.iter_mut().filter(|row| row.full_name.is_none()) {
            row.full_name = names.get(&row.user_id).map(|p| p.name.clone());
        }
        Ok(rows)
    }
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn search_students(
        &self,
        query: &StudentSearchQuery,
    ) -> Result<Vec<StudentLookupRef>, AppError> {
        self.named(self.students.all_options(&query.into()).await?)
            .await
    }

    async fn list_students(
        &self,
        query: &StudentSearchQuery,
        page: NormalizedPagination,
    ) -> Result<Page<StudentLookupRef>, AppError> {
        let found = self
            .students
            .options_page(&query.into(), page.page, page.limit)
            .await?;
        Ok(Page {
            data: self.named(found.data).await?,
            meta: found.meta,
        })
    }

    async fn find_by_user_ids(&self, user_ids: &[Uuid]) -> Result<Vec<StudentLookupRef>, AppError> {
        self.named(self.students.by_user_ids(user_ids).await?).await
    }

    async fn search_enrollments(
        &self,
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<StudentEnrollmentRef>, AppError> {
        if query.student_id.is_none() && query.classroom_id.is_none() && query.semester_id.is_none()
        {
            return Err(AppError::bad_request("PAYER_FILTER_REQUIRED"));
        }
        let found = self.students.search_enrollments(query).await?;
        let mut rows: Vec<StudentEnrollmentRef> = found.into_iter().map(Into::into).collect();
        let missing: Vec<Uuid> = rows
            .iter()
            .filter(|r| r.student_name.is_none())
            .filter_map(|r| r.student_user_id)
            .collect();
        if !missing.is_empty() {
            let names = self.identity_lookup.find_by_user_ids(&missing).await?;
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
