use platform_core::error::AppError;
use platform_core::ids::dedup_uuids;
use platform_core::service_client::ServiceClient;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::academic_types::{
    HomeroomSupervisor, LessonScope, PassingScoreQuery, ResolvedPassingScore, StudentAchievement,
    SupervisedClassroom, TimetableLesson,
};
use super::http_helpers::encode_segment;

const MAX_PASSING_SCORE_QUERIES: usize = 500;
const MAX_ACHIEVEMENT_ENROLLMENTS: usize = 2_000;

#[derive(Serialize)]
struct PassingScoresRequest<'a> {
    queries: &'a [PassingScoreQuery],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AchievementsRequest<'a> {
    semester_id: Uuid,
    enrollment_ids: &'a [Uuid],
}

#[derive(Deserialize)]
struct ExistsWire {
    exists: bool,
}

#[derive(Deserialize)]
struct SupervisesWire {
    supervises: bool,
}

#[derive(Deserialize)]
struct IdWire {
    id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SemesterContextWire {
    academic_year_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContextEmployeeWire {
    user_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContextSupervisorWire {
    employee_id: Uuid,
    #[serde(default)]
    employee: Option<ContextEmployeeWire>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClassroomContextWire {
    #[expect(dead_code, reason = "requires classroom key on context payload")]
    classroom: IgnoredAny,
    supervisor: Option<ContextSupervisorWire>,
}

pub(super) async fn fetch_exists(
    client: &ServiceClient,
    base_url: &str,
    path: &str,
) -> Result<bool, AppError> {
    let resp: ExistsWire = client.get_data(base_url, path).await?;
    Ok(resp.exists)
}

pub(super) async fn fetch_supervises(
    client: &ServiceClient,
    base_url: &str,
    path: &str,
) -> Result<bool, AppError> {
    let resp: SupervisesWire = client.get_data(base_url, path).await?;
    Ok(resp.supervises)
}

pub(super) async fn fetch_optional_id(
    client: &ServiceClient,
    base_url: &str,
    path: &str,
) -> Result<Option<Uuid>, AppError> {
    let resp: Option<IdWire> = client.get_data(base_url, path).await?;
    Ok(resp.map(|item| item.id))
}

pub(super) async fn find_passing_scores(
    client: &ServiceClient,
    base_url: &str,
    queries: &[PassingScoreQuery],
) -> Result<Vec<ResolvedPassingScore>, AppError> {
    if queries.is_empty() {
        return Ok(Vec::new());
    }
    let mut rows = Vec::with_capacity(queries.len());
    for chunk in queries.chunks(MAX_PASSING_SCORE_QUERIES) {
        let batch: Vec<ResolvedPassingScore> = client
            .post_data(
                base_url,
                "/curriculum-subjects/passing-scores",
                &PassingScoresRequest { queries: chunk },
            )
            .await?;
        rows.extend(batch);
    }
    Ok(rows)
}

pub(super) async fn find_homeroom_supervisor(
    client: &ServiceClient,
    base_url: &str,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<HomeroomSupervisor>, AppError> {
    let path = format!("/classrooms/{classroom_id}/context?semesterId={semester_id}");
    let ctx: Option<ClassroomContextWire> = client.get_data(base_url, &path).await?;
    let Some(ctx) = ctx else {
        return Ok(None);
    };
    let Some(supervisor) = ctx.supervisor else {
        return Ok(None);
    };
    let Some(employee) = supervisor.employee else {
        return Err(AppError::service_unavailable(
            "Data wali kelas pada layanan akademik tidak lengkap",
        ));
    };
    Ok(Some(HomeroomSupervisor {
        employee_id: supervisor.employee_id,
        user_id: employee.user_id,
    }))
}

pub(super) async fn list_semester_classrooms(
    client: &ServiceClient,
    base_url: &str,
    semester_id: Uuid,
) -> Result<Vec<SupervisedClassroom>, AppError> {
    let semester: Option<SemesterContextWire> = client
        .get_data(base_url, &format!("/semesters/{semester_id}/context"))
        .await?;
    let Some(semester) = semester else {
        return Ok(Vec::new());
    };
    client
        .get_data(
            base_url,
            &format!("/classrooms/by-academic-year/{}", semester.academic_year_id),
        )
        .await
}

pub(super) async fn list_lessons(
    client: &ServiceClient,
    base_url: &str,
    scope: LessonScope,
    day: &str,
) -> Result<Vec<TimetableLesson>, AppError> {
    let encoded_day = encode_segment(day.trim());
    let scope_param = match scope {
        LessonScope::Classroom(id) => format!("classroomId={id}"),
        LessonScope::Employee(id) => format!("employeeId={id}"),
    };
    let path = format!("/schedules/lessons?day={encoded_day}&{scope_param}");
    client.get_data(base_url, &path).await
}

pub(super) async fn list_achievements(
    client: &ServiceClient,
    base_url: &str,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<Vec<StudentAchievement>, AppError> {
    let unique = dedup_uuids(enrollment_ids.iter().copied());
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    let mut rows = Vec::with_capacity(unique.len());
    for chunk in unique.chunks(MAX_ACHIEVEMENT_ENROLLMENTS) {
        let batch: Vec<StudentAchievement> = client
            .post_data(
                base_url,
                "/achievements/by-enrollments",
                &AchievementsRequest {
                    semester_id,
                    enrollment_ids: chunk,
                },
            )
            .await?;
        rows.extend(batch);
    }
    Ok(rows)
}
