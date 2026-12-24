use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::policy::{ExamCategory, ExamType, category_of};

use super::{ScheduleScope, forbidden_schedule};

#[derive(Debug, Clone)]
pub(crate) struct ActivityScopeTarget {
    pub exam_type: ExamType,
    pub semester_id: Uuid,
    pub grade_id: Uuid,
    pub subject_id: Uuid,
    pub created_by_id: Option<Uuid>,
    pub classroom_ids: Option<Vec<Uuid>>,
}

impl ScheduleScope {
    async fn can_read_activity(&mut self, act: &ActivityScopeTarget) -> Result<bool, AppError> {
        if self.all_read() {
            return Ok(true);
        }
        if category_of(act.exam_type) == ExamCategory::Exam {
            return Ok(false);
        }
        if act.created_by_id == Some(self.user_id) {
            return Ok(true);
        }
        if let Some(rooms) = act.classroom_ids.as_deref().filter(|r| !r.is_empty()) {
            let pairs = self.pairs_for(act.semester_id).await?;
            return Ok(rooms.iter().any(|rid| {
                pairs
                    .iter()
                    .any(|p| p.subject_id == act.subject_id && p.classroom_id == *rid)
            }));
        }
        self.teaches_grade(act.semester_id, act.subject_id, act.grade_id)
            .await
    }

    pub(crate) async fn assert_can_read_activity(
        &mut self,
        act: &ActivityScopeTarget,
    ) -> Result<(), AppError> {
        if self.can_read_activity(act).await? {
            return Ok(());
        }
        Err(forbidden_schedule())
    }

    pub(crate) async fn assert_can_manage_activity(
        &mut self,
        act: &ActivityScopeTarget,
        classroom_ids: Option<&[Uuid]>,
    ) -> Result<(), AppError> {
        if act.exam_type == ExamType::Final && !self.has_manage_all() {
            return Err(AppError::forbidden("FINAL_ADMIN_ONLY"));
        }
        if self.all_manage() {
            return Ok(());
        }
        if category_of(act.exam_type) == ExamCategory::Exam {
            return Err(AppError::forbidden("EXAM_ADMIN_ONLY"));
        }
        let target_rooms = classroom_ids
            .filter(|r| !r.is_empty())
            .or_else(|| act.classroom_ids.as_deref().filter(|r| !r.is_empty()));
        if let Some(rooms) = target_rooms {
            if act.created_by_id == Some(self.user_id) && classroom_ids.is_none() {
                return Ok(());
            }
            let pairs = self.pairs_for(act.semester_id).await?;
            let ok = rooms.iter().all(|rid| {
                pairs
                    .iter()
                    .any(|p| p.subject_id == act.subject_id && p.classroom_id == *rid)
            });
            return ok.then_some(()).ok_or_else(forbidden_schedule);
        }
        let ok = act.created_by_id == Some(self.user_id)
            || self
                .teaches_grade(act.semester_id, act.subject_id, act.grade_id)
                .await?;
        ok.then_some(()).ok_or_else(forbidden_schedule)
    }

    pub(crate) async fn filter_activities<T>(
        &mut self,
        activities: Vec<T>,
        target: impl Fn(&T) -> ActivityScopeTarget,
    ) -> Result<Vec<T>, AppError> {
        if self.all_read() {
            return Ok(activities);
        }
        let mut kept = Vec::new();
        for item in activities {
            if self.can_read_activity(&target(&item)).await? {
                kept.push(item);
            }
        }
        Ok(kept)
    }
}
