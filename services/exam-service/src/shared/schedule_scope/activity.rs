use uuid::Uuid;

use crate::error::ExamError;
use crate::shared::policy::{ExamCategory, ExamType, category_of};

use super::{ScheduleScope, forbidden_schedule};

const ERR_FINAL_ACTIVITY: &str =
    "Asesmen Sumatif Akhir Semester (ASAS) hanya dapat dibuat oleh tata usaha atau kurikulum.";
const ERR_EXAM_ACTIVITY: &str =
    "Kegiatan ujian hanya dapat dikelola oleh panitia atau admin ujian.";

#[derive(Debug, Clone)]
pub struct ActivityScopeTarget {
    pub exam_type: ExamType,
    pub semester_id: Uuid,
    pub grade_id: Uuid,
    pub subject_id: Uuid,
    pub created_by_id: Option<Uuid>,
    pub classroom_ids: Option<Vec<Uuid>>,
}

impl ScheduleScope {
    async fn can_read_activity(&mut self, act: &ActivityScopeTarget) -> Result<bool, ExamError> {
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

    pub async fn assert_can_read_activity(
        &mut self,
        act: &ActivityScopeTarget,
    ) -> Result<(), ExamError> {
        if self.can_read_activity(act).await? {
            return Ok(());
        }
        Err(forbidden_schedule())
    }

    pub async fn assert_can_manage_activity(
        &mut self,
        act: &ActivityScopeTarget,
        classroom_ids: Option<&[Uuid]>,
    ) -> Result<(), ExamError> {
        if act.exam_type == ExamType::Final && !self.has_manage_all() {
            return Err(ExamError::forbidden_code(
                "FINAL_ADMIN_ONLY",
                ERR_FINAL_ACTIVITY,
            ));
        }
        if self.all_manage() {
            return Ok(());
        }
        if category_of(act.exam_type) == ExamCategory::Exam {
            return Err(ExamError::forbidden_code(
                "EXAM_ADMIN_ONLY",
                ERR_EXAM_ACTIVITY,
            ));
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

    pub async fn filter_activities<T>(
        &mut self,
        activities: Vec<T>,
        target: impl Fn(&T) -> ActivityScopeTarget,
    ) -> Result<Vec<T>, ExamError> {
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
