mod activity;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::platform::academic::{AcademicLookupPort, TeachingAssignmentRef};
use crate::platform::hr::HrLookupPort;
use crate::shared::policy::{ExamCategory, ExamType, category_of};
use crate::shared::teacher_scope::has_permission;

pub use activity::ActivityScopeTarget;

const ERR_SCHEDULE_FORBIDDEN: &str = "Anda tidak berwenang pada kegiatan atau jadwal ini";
const ERR_FINAL_SCHEDULE: &str =
    "Asesmen Sumatif Akhir Semester (ASAS) hanya dapat dikelola oleh admin ujian.";
const ERR_EXAM_SCHEDULE: &str = "Jadwal ujian hanya dapat dikelola oleh panitia atau admin ujian.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScopeAccess {
    Teacher,
    EventsRead,
    EventsManage,
    ManageAll,
}

#[derive(Debug, Clone, Copy)]
enum CachedEmployee {
    Unloaded,
    Loaded(Option<Uuid>),
}

#[derive(Debug, Clone)]
pub struct ScheduleScopeTarget {
    pub exam_type: ExamType,
    pub is_makeup: bool,
    pub subject_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub created_by_id: Option<Uuid>,
}

pub struct ScheduleScope {
    access: ScopeAccess,
    pub(super) user_id: Uuid,
    hr: Arc<dyn HrLookupPort>,
    academic: Arc<dyn AcademicLookupPort>,
    employee_id: CachedEmployee,
    assignments: HashMap<Uuid, Vec<TeachingAssignmentRef>>,
    grades: HashMap<Uuid, HashMap<Uuid, HashSet<Uuid>>>,
}

impl ScheduleScope {
    pub fn for_user(
        hr: Arc<dyn HrLookupPort>,
        academic: Arc<dyn AcademicLookupPort>,
        user: &AuthenticatedUser,
    ) -> Result<Self, ExamError> {
        let access = if has_permission(user, "exam-schedules.manage-all") {
            ScopeAccess::ManageAll
        } else if has_permission(user, "exam-events.manage") {
            ScopeAccess::EventsManage
        } else if has_permission(user, "exam-events.read") {
            ScopeAccess::EventsRead
        } else {
            ScopeAccess::Teacher
        };
        Ok(Self {
            access,
            user_id: user.user_uuid()?,
            hr,
            academic,
            employee_id: CachedEmployee::Unloaded,
            assignments: HashMap::new(),
            grades: HashMap::new(),
        })
    }

    pub const fn has_manage_all(&self) -> bool {
        matches!(self.access, ScopeAccess::ManageAll)
    }

    pub const fn all_manage(&self) -> bool {
        matches!(
            self.access,
            ScopeAccess::ManageAll | ScopeAccess::EventsManage
        )
    }

    pub const fn all_read(&self) -> bool {
        !matches!(self.access, ScopeAccess::Teacher)
    }

    pub const fn non_exam_only(&self) -> bool {
        !self.all_manage()
    }

    pub async fn pairs_for(&mut self, sem: Uuid) -> Result<Vec<TeachingAssignmentRef>, ExamError> {
        if let Some(cached) = self.assignments.get(&sem) {
            return Ok(cached.clone());
        }
        let emp_id = match self.employee_id {
            CachedEmployee::Loaded(id) => id,
            CachedEmployee::Unloaded => {
                let fetched = self.hr.find_employee_id_by_user_id(self.user_id).await?;
                self.employee_id = CachedEmployee::Loaded(fetched);
                fetched
            }
        };
        let pairs = match emp_id {
            Some(id) => self.academic.teaching_assignments_of(id, sem).await?,
            None => Vec::new(),
        };
        self.assignments.insert(sem, pairs.clone());
        Ok(pairs)
    }

    pub(super) async fn teaches_grade(
        &mut self,
        sem: Uuid,
        subj: Uuid,
        grade: Uuid,
    ) -> Result<bool, ExamError> {
        if !self.grades.contains_key(&sem) {
            let pairs = self.pairs_for(sem).await?;
            let ids: Vec<Uuid> = pairs
                .iter()
                .map(|p| p.classroom_id)
                .collect::<HashSet<_>>()
                .into_iter()
                .collect();
            let by_room: HashMap<Uuid, Uuid> = self
                .academic
                .classrooms_by_ids(&ids)
                .await?
                .into_iter()
                .map(|r| (r.id, r.grade_id))
                .collect();
            let mut by_subj: HashMap<Uuid, HashSet<Uuid>> = HashMap::new();
            for pair in pairs {
                if let Some(&gid) = by_room.get(&pair.classroom_id) {
                    by_subj.entry(pair.subject_id).or_default().insert(gid);
                }
            }
            self.grades.insert(sem, by_subj);
        }
        Ok(self
            .grades
            .get(&sem)
            .and_then(|m| m.get(&subj))
            .is_some_and(|set| set.contains(&grade)))
    }

    async fn teaches_room(&mut self, sem: Uuid, subj: Uuid, room: Uuid) -> Result<bool, ExamError> {
        let pairs = self.pairs_for(sem).await?;
        Ok(pairs
            .iter()
            .any(|p| p.subject_id == subj && p.classroom_id == room))
    }

    pub async fn assert_can_read_schedule(
        &mut self,
        sched: &ScheduleScopeTarget,
    ) -> Result<(), ExamError> {
        let ok = self.all_read()
            || (category_of(sched.exam_type) == ExamCategory::NonExam
                && sched.created_by_id == Some(self.user_id))
            || self
                .teaches_room(sched.semester_id, sched.subject_id, sched.classroom_id)
                .await?;
        ok.then_some(()).ok_or_else(forbidden_schedule)
    }

    pub async fn assert_can_manage_schedule(
        &mut self,
        sched: &ScheduleScopeTarget,
    ) -> Result<(), ExamError> {
        if sched.exam_type == ExamType::Final && !sched.is_makeup && !self.has_manage_all() {
            return Err(ExamError::forbidden_code(
                "FINAL_ADMIN_ONLY",
                ERR_FINAL_SCHEDULE,
            ));
        }
        if self.all_manage() {
            return Ok(());
        }
        if category_of(sched.exam_type) == ExamCategory::Exam {
            let ok = sched.is_makeup
                && self
                    .teaches_room(sched.semester_id, sched.subject_id, sched.classroom_id)
                    .await?;
            return ok
                .then_some(())
                .ok_or_else(|| ExamError::forbidden_code("EXAM_ADMIN_ONLY", ERR_EXAM_SCHEDULE));
        }
        let ok = sched.created_by_id == Some(self.user_id)
            || self
                .teaches_room(sched.semester_id, sched.subject_id, sched.classroom_id)
                .await?;
        ok.then_some(()).ok_or_else(forbidden_schedule)
    }
}

pub(super) fn forbidden_schedule() -> ExamError {
    ExamError::forbidden_code("SCHEDULE_FORBIDDEN", ERR_SCHEDULE_FORBIDDEN)
}
