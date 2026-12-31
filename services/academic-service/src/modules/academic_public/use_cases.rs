use service_kit::error::AppError;
use sqlx::PgPool;

use super::domain::build_summary;
use super::dto::AcademicPublicSummaryDto;
use super::lists::{
    AcademicPublicAchievementDto, AcademicPublicCalendarEntryDto, AcademicPublicTimetableDto,
};
use super::repo;
use super::timetable::build_timetable;

pub(crate) async fn get_summary(pool: &PgPool) -> Result<AcademicPublicSummaryDto, AppError> {
    let (raw, achievements, timetable, calendar) = tokio::try_join!(
        repo::load_raw_summary(pool),
        list_achievements(pool),
        list_timetable(pool),
        list_calendar(pool),
    )?;
    Ok(AcademicPublicSummaryDto {
        achievements,
        timetable,
        calendar,
        ..build_summary(raw)
    })
}

pub(crate) async fn list_achievements(
    pool: &PgPool,
) -> Result<Vec<AcademicPublicAchievementDto>, AppError> {
    repo::lists::fetch_achievements(pool).await
}

pub(crate) async fn list_timetable(
    pool: &PgPool,
) -> Result<Vec<AcademicPublicTimetableDto>, AppError> {
    let (lessons, breaks) = tokio::try_join!(
        repo::timetable::fetch_lessons(pool),
        repo::timetable::fetch_breaks(pool),
    )?;
    Ok(build_timetable(lessons, &breaks))
}

pub(crate) async fn list_calendar(
    pool: &PgPool,
) -> Result<Vec<AcademicPublicCalendarEntryDto>, AppError> {
    repo::lists::fetch_calendar(pool).await
}
