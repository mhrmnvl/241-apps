use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::dashboard::domain::{SemesterContext, resolve_semester_context};
use crate::modules::dashboard::dto::{
    StudentGuidanceProfileDto, StudentProfileGatePassDto, StudentProfileIncidentDto,
    StudentProfileLetterDto, StudentWarningHistoryItemDto,
};
use crate::modules::dashboard::repo::profile_incidents_cases::{
    self, ProfileCaseRow, map_profile_case,
};
use crate::modules::dashboard::repo::profile_letters_passes;
use crate::modules::dashboard::repo::profile_meta::{self, StudentSnapshotRow};
use crate::modules::dashboard::use_cases::identity::{
    ResolvedIdentity, clean_opt, resolve_identity, resolve_names,
};
use crate::modules::incidents::IncidentKind;
use crate::platform::student_lookup::StudentBasicRef;
use crate::state::CounselingState;

struct ProfileRecords {
    identity: ResolvedIdentity,
    semester_points: i64,
    cumulative_points: i64,
    active_warning_level: Option<i16>,
    warning_history: Vec<StudentWarningHistoryItemDto>,
    incidents: Vec<StudentProfileIncidentDto>,
    cases: Vec<ProfileCaseRow>,
    letters: Vec<StudentProfileLetterDto>,
    gate_passes: Vec<StudentProfileGatePassDto>,
}

async fn load_profile_records(
    state: &CounselingState,
    student_id: Uuid,
    requested_semester_id: Option<Uuid>,
    ctx: &SemesterContext,
    identity_input: (Option<StudentBasicRef>, Option<StudentSnapshotRow>),
) -> Result<ProfileRecords, AppError> {
    let points_target = requested_semester_id.or(ctx.active_semester_id);
    let (
        identity,
        (semester_points, cumulative_points),
        active_warning_level,
        warning_history,
        incidents,
        cases,
        letters,
        gate_passes,
    ) = tokio::try_join!(
        resolve_identity(state, student_id, identity_input.0, identity_input.1),
        profile_meta::load_student_points(&state.pool, student_id, points_target),
        profile_meta::load_active_warning_level(
            &state.pool,
            student_id,
            ctx.active_academic_year_label.as_deref(),
            &ctx.active_year_semester_ids,
        ),
        profile_meta::load_warning_history(&state.pool, student_id),
        profile_incidents_cases::load_student_incidents(
            &state.pool,
            student_id,
            requested_semester_id
        ),
        profile_incidents_cases::load_student_cases(&state.pool, student_id, requested_semester_id),
        profile_letters_passes::load_student_letters(
            &state.pool,
            student_id,
            requested_semester_id
        ),
        profile_letters_passes::load_student_gate_passes(
            &state.pool,
            student_id,
            requested_semester_id
        ),
    )?;
    Ok(ProfileRecords {
        identity,
        semester_points,
        cumulative_points,
        active_warning_level,
        warning_history,
        incidents,
        cases,
        letters,
        gate_passes,
    })
}

fn assemble_profile(
    student_id: Uuid,
    requested_semester_id: Option<Uuid>,
    ctx: SemesterContext,
    records: ProfileRecords,
    names: &HashMap<Uuid, String>,
    name_lookup_uid: Option<Uuid>,
) -> Result<StudentGuidanceProfileDto, AppError> {
    let student_name = name_lookup_uid
        .and_then(|uid| clean_opt(names.get(&uid).cloned()))
        .unwrap_or(records.identity.fallback_name);
    let cases = records
        .cases
        .into_iter()
        .map(|row| {
            let counselor = row
                .assigned_counselor_user_id
                .and_then(|uid| clean_opt(names.get(&uid).cloned()));
            map_profile_case(row, counselor)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let violation_count = i64::try_from(
        records
            .incidents
            .iter()
            .filter(|i| i.kind == IncidentKind::Violation)
            .count(),
    )
    .unwrap_or(0);
    let tardiness_count = i64::try_from(
        records
            .incidents
            .iter()
            .filter(|i| i.kind == IncidentKind::Tardiness)
            .count(),
    )
    .unwrap_or(0);

    Ok(StudentGuidanceProfileDto {
        student_id,
        student_user_id: records.identity.student_user_id,
        student_nis: records.identity.student_nis,
        student_name,
        classroom_name: records.identity.classroom_name,
        semester_id: requested_semester_id,
        active_academic_year_label: ctx.active_academic_year_label,
        violation_count,
        tardiness_count,
        semester_points: records.semester_points,
        cumulative_points: records.cumulative_points,
        active_warning_level: records.active_warning_level,
        warning_history: records.warning_history,
        incidents: records.incidents,
        cases,
        letters: records.letters,
        gate_passes: records.gate_passes,
    })
}

pub(crate) async fn execute(
    state: &CounselingState,
    student_id: Uuid,
    requested_semester_id: Option<Uuid>,
) -> Result<StudentGuidanceProfileDto, AppError> {
    let student_ids = [student_id];
    let (semesters, students) = tokio::try_join!(
        state.academic_lookup.list_semesters(),
        state.student_lookup.by_ids(&student_ids),
    )?;
    let basic = students.into_iter().find(|s| s.id == student_id);
    let snapshot = if basic.is_none() {
        profile_meta::find_student_snapshot(&state.pool, student_id).await?
    } else {
        None
    };
    if basic.is_none() && snapshot.is_none() {
        return Err(AppError::not_found("Data santri tidak ditemukan"));
    }

    let ctx = resolve_semester_context(&semesters, requested_semester_id);
    let has_basic = basic.is_some();
    let records = load_profile_records(
        state,
        student_id,
        requested_semester_id,
        &ctx,
        (basic, snapshot),
    )
    .await?;
    let name_lookup_uid = has_basic
        .then_some(records.identity.student_user_id)
        .flatten();
    let names = resolve_names(state, name_lookup_uid, &records.cases).await?;
    assemble_profile(
        student_id,
        requested_semester_id,
        ctx,
        records,
        &names,
        name_lookup_uid,
    )
}
