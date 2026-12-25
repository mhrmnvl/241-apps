use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::platform::academic::{AcademicLookupPort, TeachingPair};
use crate::platform::employee::EmployeeLookupPort;

pub use crate::shared::grading_scope::GradingScope;
pub use crate::shared::schedule_scope::{ActivityScopeTarget, ScheduleScope, ScheduleScopeTarget};

pub fn has_permission(user: &AuthenticatedUser, code: &str) -> bool {
    assert_permissions(user, &[code]).is_ok()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeacherScopeResult {
    All,
    Scoped(Vec<TeachingPair>),
}

impl TeacherScopeResult {
    pub fn assert_covers(&self, subject_id: Uuid, grade_id: Uuid) -> Result<(), AppError> {
        let Self::Scoped(pairs) = self else {
            return Ok(());
        };
        if pairs
            .iter()
            .any(|p| p.subject_id == subject_id && p.grade_id == grade_id)
        {
            Ok(())
        } else {
            Err(AppError::forbidden("SUBJECT_AND_GRADE_NOT_YOURS"))
        }
    }
}

pub struct TeacherScope;

impl TeacherScope {
    pub async fn for_user(
        employee: &dyn EmployeeLookupPort,
        academic: &dyn AcademicLookupPort,
        user: &AuthenticatedUser,
    ) -> Result<TeacherScopeResult, AppError> {
        if has_permission(user, "exam-questions.manage-all") {
            return Ok(TeacherScopeResult::All);
        }
        let user_id = user.user_uuid()?;
        let Some(emp_id) = employee.find_employee_id_by_user_id(user_id).await? else {
            return Ok(TeacherScopeResult::Scoped(Vec::new()));
        };
        Ok(TeacherScopeResult::Scoped(
            academic.teaching_pairs_of(emp_id).await?,
        ))
    }

    pub async fn employee_id_of(
        employee: &dyn EmployeeLookupPort,
        user: &AuthenticatedUser,
    ) -> Result<Uuid, AppError> {
        let user_id = user.user_uuid()?;
        employee
            .find_employee_id_by_user_id(user_id)
            .await?
            .ok_or_else(|| AppError::forbidden("ACCOUNT_NOT_LINKED_TO_EMPLOYEE"))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use async_trait::async_trait;
    use axum::http::StatusCode;
    use platform_core::error::AppError;

    use super::*;
    use crate::platform::academic::{
        ActiveSemester, ClassroomRef, GradeRef, SubjectRef, TeachingAssignmentRef,
    };
    use crate::platform::employee::EmployeeRef;
    use crate::shared::policy::ExamType;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    struct FakeEmployee {
        employee_id: Option<Uuid>,
    }

    #[async_trait]
    impl EmployeeLookupPort for FakeEmployee {
        async fn find_employee_id_by_user_id(
            &self,
            _user_id: Uuid,
        ) -> Result<Option<Uuid>, AppError> {
            Ok(self.employee_id)
        }
        async fn employee_exists(&self, _id: Uuid) -> Result<bool, AppError> {
            Ok(true)
        }
        async fn employees_by_ids(&self, _ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError> {
            Ok(Vec::new())
        }
    }

    struct FakeAcademic {
        pairs: Vec<TeachingPair>,
        assignments: Vec<TeachingAssignmentRef>,
        classrooms: Vec<ClassroomRef>,
    }

    #[async_trait]
    impl AcademicLookupPort for FakeAcademic {
        async fn active_semester(&self) -> Result<Option<ActiveSemester>, AppError> {
            Ok(None)
        }
        async fn teaching_assignments_of(
            &self,
            _employee_id: Uuid,
            _semester_id: Uuid,
        ) -> Result<Vec<TeachingAssignmentRef>, AppError> {
            Ok(self.assignments.clone())
        }
        async fn teaching_pairs_of(
            &self,
            _employee_id: Uuid,
        ) -> Result<Vec<TeachingPair>, AppError> {
            Ok(self.pairs.clone())
        }
        async fn classrooms_by_ids(&self, _ids: &[Uuid]) -> Result<Vec<ClassroomRef>, AppError> {
            Ok(self.classrooms.clone())
        }
        async fn classrooms_of_year(&self, _id: Uuid) -> Result<Vec<ClassroomRef>, AppError> {
            Ok(Vec::new())
        }
        async fn grades_by_ids(&self, _ids: &[Uuid]) -> Result<Vec<GradeRef>, AppError> {
            Ok(Vec::new())
        }
        async fn subjects_by_ids(&self, _ids: &[Uuid]) -> Result<Vec<SubjectRef>, AppError> {
            Ok(Vec::new())
        }
    }

    fn user_with(id: Uuid, permissions: &[&str]) -> AuthenticatedUser {
        AuthenticatedUser {
            user_id: id.to_string(),
            username: "u".to_owned(),
            session_id: Uuid::new_v4().to_string(),
            roles: Vec::new(),
            permissions: permissions.iter().map(|p| (*p).to_owned()).collect(),
        }
    }

    #[tokio::test]
    async fn teacher_scope_checks_manage_all_and_teaching_pairs() -> TestResult {
        let subject = Uuid::new_v4();
        let grade = Uuid::new_v4();
        let emp = Uuid::new_v4();
        let employee = FakeEmployee {
            employee_id: Some(emp),
        };
        let academic = FakeAcademic {
            pairs: vec![TeachingPair {
                subject_id: subject,
                grade_id: grade,
                subject_name: "Matematika".to_owned(),
            }],
            assignments: Vec::new(),
            classrooms: Vec::new(),
        };

        let admin = user_with(Uuid::new_v4(), &["exam-questions.manage-all"]);
        let all_scope = TeacherScope::for_user(&employee, &academic, &admin).await?;
        assert_eq!(all_scope, TeacherScopeResult::All);
        all_scope.assert_covers(Uuid::new_v4(), Uuid::new_v4())?;

        let teacher = user_with(Uuid::new_v4(), &["exam-questions.create"]);
        let scoped = TeacherScope::for_user(&employee, &academic, &teacher).await?;
        scoped.assert_covers(subject, grade)?;
        let err = scoped.assert_covers(Uuid::new_v4(), grade).err();
        assert_eq!(err.map(|e| e.status_code()), Some(StatusCode::FORBIDDEN));
        assert_eq!(
            TeacherScope::employee_id_of(&employee, &teacher).await?,
            emp
        );
        Ok(())
    }

    struct ScopeFixture {
        sem: Uuid,
        subj: Uuid,
        room: Uuid,
        grade: Uuid,
        employee: Arc<dyn EmployeeLookupPort>,
        academic: Arc<dyn AcademicLookupPort>,
    }

    fn teacher_fixture() -> ScopeFixture {
        let sem = Uuid::new_v4();
        let subj = Uuid::new_v4();
        let room = Uuid::new_v4();
        let grade = Uuid::new_v4();
        let employee: Arc<dyn EmployeeLookupPort> = Arc::new(FakeEmployee {
            employee_id: Some(Uuid::new_v4()),
        });
        let academic: Arc<dyn AcademicLookupPort> = Arc::new(FakeAcademic {
            pairs: Vec::new(),
            assignments: vec![TeachingAssignmentRef {
                subject_id: subj,
                classroom_id: room,
            }],
            classrooms: vec![ClassroomRef {
                id: room,
                grade_id: grade,
                academic_year_id: Uuid::new_v4(),
                name: Some("7A".to_owned()),
            }],
        });
        ScopeFixture {
            sem,
            subj,
            room,
            grade,
            employee,
            academic,
        }
    }

    #[tokio::test]
    async fn schedule_scope_enforces_activity_rules_and_filtering() -> TestResult {
        let f = teacher_fixture();
        let teacher = user_with(Uuid::new_v4(), &["exam-schedules.manage"]);
        let mut scope = ScheduleScope::for_user(f.employee, f.academic, &teacher)?;
        assert!(!scope.all_read());
        assert!(!scope.all_manage());
        assert!(scope.non_exam_only());

        let base = ActivityScopeTarget {
            exam_type: ExamType::Final,
            semester_id: f.sem,
            grade_id: f.grade,
            subject_id: f.subj,
            created_by_id: None,
            classroom_ids: None,
        };
        assert!(matches!(
            scope.assert_can_manage_activity(&base, None).await,
            Err(AppError::Forbidden(refusal)) if refusal.code == "FINAL_ADMIN_ONLY"
        ));
        let midterm = ActivityScopeTarget {
            exam_type: ExamType::Midterm,
            ..base.clone()
        };
        assert!(matches!(
            scope.assert_can_manage_activity(&midterm, None).await,
            Err(AppError::Forbidden(refusal)) if refusal.code == "EXAM_ADMIN_ONLY"
        ));
        let daily = ActivityScopeTarget {
            exam_type: ExamType::Daily,
            ..base
        };
        scope.assert_can_read_activity(&daily).await?;
        scope
            .assert_can_manage_activity(&daily, Some(&[f.room]))
            .await?;
        let filtered = scope
            .filter_activities(vec![daily, midterm], Clone::clone)
            .await?;
        assert_eq!(filtered.len(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn schedule_scope_allows_teacher_makeup_for_assigned_class() -> TestResult {
        let f = teacher_fixture();
        let teacher = user_with(Uuid::new_v4(), &["exam-schedules.manage"]);
        let mut scope = ScheduleScope::for_user(f.employee, f.academic, &teacher)?;
        let makeup = ScheduleScopeTarget {
            exam_type: ExamType::Midterm,
            is_makeup: true,
            subject_id: f.subj,
            classroom_id: f.room,
            semester_id: f.sem,
            created_by_id: None,
        };
        scope.assert_can_manage_schedule(&makeup).await?;
        Ok(())
    }

    #[tokio::test]
    async fn grading_scope_separates_read_write_and_all_permissions() -> TestResult {
        let sem = Uuid::new_v4();
        let subj = Uuid::new_v4();
        let room = Uuid::new_v4();
        let employee: Arc<dyn EmployeeLookupPort> = Arc::new(FakeEmployee {
            employee_id: Some(Uuid::new_v4()),
        });
        let academic: Arc<dyn AcademicLookupPort> = Arc::new(FakeAcademic {
            pairs: Vec::new(),
            assignments: vec![TeachingAssignmentRef {
                subject_id: subj,
                classroom_id: room,
            }],
            classrooms: Vec::new(),
        });

        let reader = user_with(Uuid::new_v4(), &["exam-grading.read"]);
        let mut r_scope =
            GradingScope::for_read(Arc::clone(&employee), Arc::clone(&academic), &reader).await?;
        assert!(!r_scope.is_all());
        assert!(r_scope.allows(subj, room, sem).await?);
        assert!(!r_scope.allows(Uuid::new_v4(), room, sem).await?);

        let mut w_scope =
            GradingScope::for_write(Arc::clone(&employee), Arc::clone(&academic), &reader).await?;
        assert!(!w_scope.allows(subj, room, sem).await?);

        let manager = user_with(Uuid::new_v4(), &["exam-grading.manage-all"]);
        let mut m_scope = GradingScope::for_write(employee, academic, &manager).await?;
        assert!(m_scope.is_all());
        assert!(m_scope.allows(Uuid::new_v4(), Uuid::new_v4(), sem).await?);
        Ok(())
    }
}
