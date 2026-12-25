use std::collections::{HashMap, HashSet};

use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_activities::ExamActivity;
use crate::modules::exam_packages::ExamPackageDetail;
use crate::modules::exam_schedules::{ExamLifecycle, ExamSchedule, ExamScheduleKind};
use crate::modules::exam_sessions::domain::ExamSession;
use crate::modules::exam_sessions::domain::my_exam_status::my_exam_status;
use crate::modules::exam_sessions::domain::session_times::effective_min_submit;
use crate::modules::exam_sessions::dto::MyExamDto;
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::sessions::StudentSeatInfo;
use crate::shared::policy::{ExamType, category_of, default_policy, try_parse_policy};
use crate::state::ExamState;

pub(crate) struct PlannedExam {
    pub schedule: ExamSchedule,
    pub pkg: Option<ExamPackageDetail>,
    pub activity: Option<ExamActivity>,
    pub session: Option<ExamSession>,
    pub event_id: Option<Uuid>,
    pub lifecycle: ExamLifecycle,
}

pub(crate) struct MyExamEnrichment {
    pub seat_of: HashMap<Uuid, StudentSeatInfo>,
    pub event_names: HashMap<Uuid, String>,
    pub participant_number: Option<String>,
    pub subject_names: HashMap<Uuid, String>,
}

fn collect_ids(planned: &[PlannedExam]) -> (Vec<Uuid>, Vec<Uuid>, Vec<Uuid>) {
    let open_events: Vec<Uuid> = planned
        .iter()
        .filter(|p| p.lifecycle == ExamLifecycle::Open)
        .filter_map(|p| p.event_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let all_events: Vec<Uuid> = planned
        .iter()
        .filter_map(|p| p.event_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let subj_ids: Vec<Uuid> = planned
        .iter()
        .filter_map(|p| {
            p.pkg
                .as_ref()
                .map(|d| d.package.subject_id)
                .or(p.schedule.subject_id)
        })
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    (open_events, all_events, subj_ids)
}

pub(crate) async fn load_enrichment(
    state: &ExamState,
    planned: &[PlannedExam],
    student_id: Uuid,
    semester_id: Uuid,
) -> Result<MyExamEnrichment, AppError> {
    let (open_events, all_events, subj_ids) = collect_ids(planned);
    let mut seat_of = HashMap::new();
    for eid in open_events {
        if let Some(seat) =
            repo::sessions::find_seat_with_room(&state.pool, eid, student_id).await?
        {
            seat_of.insert(eid, seat);
        }
    }
    let event_names = repo::sessions::find_event_names_by_ids(&state.pool, &all_events).await?;
    let participant_number = if planned.is_empty() {
        None
    } else {
        state
            .student
            .find_participant_number(student_id, semester_id)
            .await
            .ok()
            .flatten()
    };
    let subject_names = if subj_ids.is_empty() {
        HashMap::new()
    } else {
        state
            .academic
            .subjects_by_ids(&subj_ids)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|s| (s.id, s.name))
            .collect()
    };
    Ok(MyExamEnrichment {
        seat_of,
        event_names,
        participant_number,
        subject_names,
    })
}

fn title_for(row: &PlannedExam, subject_name: Option<&str>) -> String {
    let base = row
        .schedule
        .package_title
        .as_deref()
        .or_else(|| row.pkg.as_ref().map(|d| d.package.title.as_str()))
        .filter(|t| !t.is_empty())
        .or(subject_name)
        .unwrap_or_default();
    if row.schedule.kind == ExamScheduleKind::Makeup {
        format!("{base} (Susulan)")
    } else {
        base.to_owned()
    }
}

fn policy_min_submit(row: &PlannedExam) -> i32 {
    let base = default_policy(ExamType::Midterm);
    let pol = row
        .schedule
        .activity_policy
        .as_ref()
        .and_then(|v| try_parse_policy(v, base))
        .unwrap_or(base);
    effective_min_submit(Some(&pol), row.schedule.min_submit_minutes)
}

pub(crate) fn build_my_exam_dto(
    row: &PlannedExam,
    enrichment: &MyExamEnrichment,
    now: Timestamp,
) -> MyExamDto {
    let seat = row
        .event_id
        .filter(|_| row.lifecycle == ExamLifecycle::Open)
        .and_then(|eid| enrichment.seat_of.get(&eid));
    let subject_id = row
        .pkg
        .as_ref()
        .map(|d| d.package.subject_id)
        .or(row.schedule.subject_id)
        .unwrap_or_else(Uuid::nil);
    let subject_name = enrichment.subject_names.get(&subject_id).cloned();
    let status = my_exam_status(
        row.schedule.starts_at,
        row.session.as_ref().map(|s| s.status),
        now,
        row.lifecycle,
    );
    MyExamDto {
        id: row.schedule.id,
        title: title_for(row, subject_name.as_deref()),
        subject_id,
        subject_name,
        exam_type: row.schedule.exam_type,
        category: category_of(row.schedule.exam_type),
        starts_at: row.schedule.starts_at,
        ends_at: row.schedule.ends_at,
        duration_minutes: row.schedule.duration_minutes,
        min_submit_minutes: policy_min_submit(row),
        status,
        session_id: row.session.as_ref().map(|s| s.id),
        activity_id: row.activity.as_ref().map(|a| a.id),
        activity_status: row.activity.as_ref().map(|a| a.status),
        event_id: row.event_id,
        event_name: row
            .event_id
            .and_then(|eid| enrichment.event_names.get(&eid).cloned()),
        lifecycle: row.lifecycle,
        room_name: seat.map(|s| s.room_name.clone()),
        seat_number: seat.map(|s| s.seat_number),
        participant_number: enrichment.participant_number.clone(),
        makeup: row.schedule.kind == ExamScheduleKind::Makeup,
        delivery_mode: row.schedule.delivery_mode,
        has_package: row.schedule.package_id.is_some(),
        offline_kind: row.activity.as_ref().and_then(|a| a.offline_kind),
    }
}
