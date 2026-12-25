use std::collections::{HashMap, HashSet};

use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_activities::{ActivityStatus, ExamActivity, find_activities_by_ids};
use crate::modules::exam_packages::{ExamPackageDetail, find_packages_by_ids};
use crate::modules::exam_schedules::{
    ExamSchedule, ExamScheduleKind, ExamScheduleStatus, OpenableSchedule,
    assess_makeup_eligibility, schedule_lifecycle,
};
use crate::modules::exam_sessions::domain::ExamSession;
use crate::modules::exam_sessions::domain::my_exam_status::runs_on_past_end;
use crate::state::ExamState;

use super::load_sittings_for_student;
use super::my_exam_mapper::PlannedExam;

async fn can_sit_makeup(
    state: &ExamState,
    makeup: &ExamSchedule,
    original: Option<&ExamSchedule>,
    student_id: Uuid,
) -> Result<bool, AppError> {
    let Some(orig) = original else {
        return Ok(false);
    };
    if orig.status != ExamScheduleStatus::Scheduled {
        return Ok(false);
    }
    let sittings =
        load_sittings_for_student(&state.pool, orig.id, student_id, Some(makeup.id)).await?;
    Ok(assess_makeup_eligibility(&sittings, false).is_eligible())
}

pub(crate) async fn filter_candidates(
    state: &ExamState,
    schedules: Vec<ExamSchedule>,
    origin_of: &HashMap<Uuid, ExamSchedule>,
    student_id: Uuid,
) -> Result<Vec<ExamSchedule>, AppError> {
    let mut out = Vec::with_capacity(schedules.len());
    for sched in schedules {
        if sched.kind == ExamScheduleKind::Makeup {
            let orig = sched.makeup_of_id.and_then(|id| origin_of.get(&id));
            if !can_sit_makeup(state, &sched, orig, student_id).await? {
                continue;
            }
        }
        out.push(sched);
    }
    Ok(out)
}

fn plan_schedule(
    schedule: ExamSchedule,
    origin_of: &HashMap<Uuid, ExamSchedule>,
    pkg_of: &HashMap<Uuid, ExamPackageDetail>,
    act_of: &HashMap<Uuid, ExamActivity>,
    session_of: &HashMap<Uuid, ExamSession>,
    now: Timestamp,
) -> Option<PlannedExam> {
    let pkg = schedule.package_id.and_then(|id| pkg_of.get(&id).cloned());
    if schedule.package_id.is_some() && pkg.is_none() {
        return None;
    }
    let src = schedule
        .makeup_of_id
        .filter(|_| schedule.kind == ExamScheduleKind::Makeup)
        .and_then(|id| origin_of.get(&id))
        .unwrap_or(&schedule);
    let activity = src.activity_id.and_then(|id| act_of.get(&id).cloned());
    if schedule.kind == ExamScheduleKind::Regular
        && activity
            .as_ref()
            .is_some_and(|a| a.status == ActivityStatus::Draft)
    {
        return None;
    }
    let session = session_of.get(&schedule.id).cloned();
    let event_id = activity.as_ref().and_then(|a| a.event_id).or(src.event_id);
    let openable = OpenableSchedule {
        status: schedule.status,
        delivery_mode: schedule.delivery_mode,
        package_id: schedule.package_id,
        kind: schedule.kind,
        starts_at: schedule.starts_at,
        ends_at: schedule.ends_at,
    };
    let raw_lc = schedule_lifecycle(
        &openable,
        activity.as_ref().map(|a| a.status),
        activity.as_ref().map(|a| (a.starts_at, a.ends_at)),
        now,
    );
    let lifecycle = runs_on_past_end(
        raw_lc,
        session.as_ref().map(|s| s.status),
        session.as_ref().map(|s| s.finalize_at),
        now,
    );
    Some(PlannedExam {
        schedule,
        pkg,
        activity,
        session,
        event_id,
        lifecycle,
    })
}

pub(crate) async fn load_planned(
    state: &ExamState,
    candidates: Vec<ExamSchedule>,
    origin_of: &HashMap<Uuid, ExamSchedule>,
    session_of: &HashMap<Uuid, ExamSession>,
    now: Timestamp,
) -> Result<Vec<PlannedExam>, AppError> {
    let pkg_ids: Vec<Uuid> = candidates
        .iter()
        .filter_map(|s| s.package_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let act_ids: Vec<Uuid> = candidates
        .iter()
        .filter_map(|s| {
            let src = s
                .makeup_of_id
                .filter(|_| s.kind == ExamScheduleKind::Makeup)
                .and_then(|id| origin_of.get(&id))
                .unwrap_or(s);
            src.activity_id
        })
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let (pkg_rows, act_rows) = tokio::try_join!(
        find_packages_by_ids(&state.pool, &pkg_ids),
        find_activities_by_ids(&state.pool, &act_ids)
    )?;
    let pkg_of: HashMap<Uuid, ExamPackageDetail> =
        pkg_rows.into_iter().map(|p| (p.package.id, p)).collect();
    let act_of: HashMap<Uuid, ExamActivity> = act_rows.into_iter().map(|a| (a.id, a)).collect();
    Ok(candidates
        .into_iter()
        .filter_map(|s| plan_schedule(s, origin_of, &pkg_of, &act_of, session_of, now))
        .collect())
}
