use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::{ExamRoomSeat, find_seat};
use crate::modules::exam_schedules::{ExamSchedule, ExamScheduleStatus};
use crate::modules::exam_sessions::domain::ExamClient;
use crate::modules::exam_sessions::domain::client_gate::ClientPlatform;
use crate::modules::exam_sessions::domain::session_times::compute_times;
use crate::modules::exam_sessions::dtos::{StartSessionRequest, StartedSessionDto};
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::sessions::NewExamSession;
use crate::platform::student::ActiveEnrollment;
use crate::shared::policy::ExamPolicy;
use crate::state::ExamState;

use super::lifecycle_gate;
use super::start_guards::{
    resume_existing, to_started_dto, verify_platform_client, verify_start_code,
};
use super::start_setup::{
    assert_window_and_policy, check_late_if_event, load_student_and_schedule, validate_start_input,
};

struct CreateSessionCtx<'a> {
    schedule: &'a ExamSchedule,
    user_id: Uuid,
    enrollment: &'a ActiveEnrollment,
    device_id: &'a str,
    seat: Option<&'a ExamRoomSeat>,
    client: ExamClient,
    policy: ExamPolicy,
    now: DateTime<Utc>,
}

async fn create_or_resume_raced(
    state: &ExamState,
    ctx: CreateSessionCtx<'_>,
) -> Result<StartedSessionDto, ExamError> {
    let times = compute_times(ctx.now, ctx.schedule.duration_minutes, ctx.schedule.ends_at);
    let created = repo::sessions::create_initial(
        &state.pool,
        &NewExamSession {
            schedule_id: ctx.schedule.id,
            student_id: ctx.enrollment.student_id,
            user_id: ctx.user_id,
            device_id: ctx.device_id.to_owned(),
            enrollment_id: ctx.enrollment.id,
            shuffle_seed: Uuid::new_v4().simple().to_string(),
            started_at: ctx.now,
            deadline: times.deadline,
            finalize_at: times.finalize_at,
            room_id: ctx.seat.map(|s| s.room_id),
            seat_number: ctx.seat.map(|s| s.seat_number),
            client: ctx.client,
            allow_late_entry: ctx.seat.is_some_and(|s| s.allow_late_entry),
            policy: ctx.policy,
        },
    )
    .await?;
    if let Some(session) = created {
        return Ok(to_started_dto(&session, ctx.now));
    }
    let raced = repo::sessions::find_by_schedule_and_student(
        &state.pool,
        ctx.schedule.id,
        ctx.enrollment.student_id,
    )
    .await?
    .ok_or_else(|| ExamError::conflict("CONFLICT", "Sesi ujian tidak dapat dibuat. Coba lagi"))?;
    resume_existing(state, raced, ctx.client, ctx.device_id, ctx.now).await
}

async fn verify_and_open(
    state: &ExamState,
    user_id: Uuid,
    schedule: &ExamSchedule,
    enrollment: &ActiveEnrollment,
    platform: ClientPlatform,
    req: &StartSessionRequest,
    now: DateTime<Utc>,
) -> Result<StartedSessionDto, ExamError> {
    let src = lifecycle_gate::source_of(&state.pool, schedule).await?;
    let seat = match src.event_id {
        Some(eid) => find_seat(&state.pool, eid, enrollment.student_id).await?,
        None => None,
    };
    let existing = repo::sessions::find_by_schedule_and_student(
        &state.pool,
        schedule.id,
        enrollment.student_id,
    )
    .await?;
    let stu_ctx = (enrollment.student_id, enrollment.semester_id);
    let policy = assert_window_and_policy(state, schedule, existing.as_ref(), stu_ctx, now).await?;
    let client = verify_platform_client(state, platform, req.seb.as_ref(), &policy).await?;
    verify_start_code(
        state,
        schedule,
        seat.as_ref(),
        enrollment.student_id,
        &req.access_code,
        now,
    )
    .await?;
    check_late_if_event(
        src.event_id,
        schedule,
        &policy,
        existing.as_ref(),
        seat.as_ref(),
        now,
    )?;
    if let Some(ex) = existing {
        return resume_existing(state, ex, client, &req.device_id, now).await;
    }
    let ctx = CreateSessionCtx {
        schedule,
        user_id,
        enrollment,
        device_id: &req.device_id,
        seat: seat.as_ref(),
        client,
        policy,
        now,
    };
    create_or_resume_raced(state, ctx).await
}

async fn start_inner(
    state: &ExamState,
    user_id: Uuid,
    schedule_id: Uuid,
    platform: ClientPlatform,
    req: StartSessionRequest,
    now: DateTime<Utc>,
) -> Result<StartedSessionDto, ExamError> {
    validate_start_input(&req)?;
    let (_, enrollment, schedule) = load_student_and_schedule(state, user_id, schedule_id).await?;
    if schedule.status != ExamScheduleStatus::Scheduled {
        return Err(ExamError::forbidden_code(
            "SCHEDULE_CANCELLED",
            "Jadwal ujian sudah dibatalkan",
        ));
    }
    verify_and_open(state, user_id, &schedule, &enrollment, platform, &req, now).await
}

pub async fn start_exam_session(
    state: &ExamState,
    user_id: Uuid,
    schedule_id: Uuid,
    platform: ClientPlatform,
    req: StartSessionRequest,
    now: DateTime<Utc>,
) -> Result<StartedSessionDto, ExamError> {
    let result = start_inner(state, user_id, schedule_id, platform, req, now).await;
    state.my_exams_cache.invalidate(&user_id).await;
    result
}
