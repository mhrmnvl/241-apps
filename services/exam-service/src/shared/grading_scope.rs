use std::collections::HashMap;
use std::sync::Arc;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::clients::academic::{AcademicLookupPort, TeachingAssignmentRef};
use crate::clients::employee::EmployeeLookupPort;
use crate::shared::teacher_scope::has_permission;

pub(crate) struct GradingScope {
    all: bool,
    empty: bool,
    employee_id: Option<Uuid>,
    academic: Arc<dyn AcademicLookupPort>,
    cache: HashMap<Uuid, Vec<TeachingAssignmentRef>>,
}

impl GradingScope {
    pub(crate) async fn for_read(
        employee: Arc<dyn EmployeeLookupPort>,
        academic: Arc<dyn AcademicLookupPort>,
        user: &AuthenticatedUser,
    ) -> Result<Self, AppError> {
        if has_permission(user, "exam-grading.manage-all")
            || has_permission(user, "exam-grading.read-all")
        {
            return Ok(Self::fixed(academic, true, false));
        }
        if !has_permission(user, "exam-grading.read") && !has_permission(user, "exam-grading.grade")
        {
            return Ok(Self::fixed(academic, false, true));
        }
        Self::scoped(employee, academic, user).await
    }

    pub(crate) async fn for_write(
        employee: Arc<dyn EmployeeLookupPort>,
        academic: Arc<dyn AcademicLookupPort>,
        user: &AuthenticatedUser,
    ) -> Result<Self, AppError> {
        if has_permission(user, "exam-grading.manage-all") {
            return Ok(Self::fixed(academic, true, false));
        }
        if !has_permission(user, "exam-grading.grade") {
            return Ok(Self::fixed(academic, false, true));
        }
        Self::scoped(employee, academic, user).await
    }

    fn fixed(academic: Arc<dyn AcademicLookupPort>, all: bool, empty: bool) -> Self {
        Self {
            all,
            empty,
            employee_id: None,
            academic,
            cache: HashMap::new(),
        }
    }

    async fn scoped(
        employee: Arc<dyn EmployeeLookupPort>,
        academic: Arc<dyn AcademicLookupPort>,
        user: &AuthenticatedUser,
    ) -> Result<Self, AppError> {
        let employee_id = employee
            .find_employee_id_by_user_id(user.user_uuid()?)
            .await?;
        Ok(Self {
            all: false,
            empty: false,
            employee_id,
            academic,
            cache: HashMap::new(),
        })
    }

    pub(crate) const fn is_all(&self) -> bool {
        self.all
    }

    pub(crate) async fn pairs_for(
        &mut self,
        semester_id: Uuid,
    ) -> Result<Vec<TeachingAssignmentRef>, AppError> {
        if self.all || self.empty {
            return Ok(Vec::new());
        }
        let Some(emp_id) = self.employee_id else {
            return Ok(Vec::new());
        };
        if let Some(cached) = self.cache.get(&semester_id) {
            return Ok(cached.clone());
        }
        let pairs = self
            .academic
            .teaching_assignments_of(emp_id, semester_id)
            .await?;
        self.cache.insert(semester_id, pairs.clone());
        Ok(pairs)
    }

    pub(crate) async fn allows(
        &mut self,
        subject_id: Uuid,
        classroom_id: Uuid,
        semester_id: Uuid,
    ) -> Result<bool, AppError> {
        if self.all {
            return Ok(true);
        }
        if self.empty {
            return Ok(false);
        }
        let pairs = self.pairs_for(semester_id).await?;
        Ok(pairs
            .iter()
            .any(|p| p.subject_id == subject_id && p.classroom_id == classroom_id))
    }
}
