use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use super::common::{TestApp, TestResult};
use super::insert_extracurricular;

#[sqlx::test(migrations = "./migrations")]
async fn extracurriculars_say_only_when_and_where_they_meet(pool: PgPool) -> TestResult {
    let scouts = insert_extracurricular(&pool, "Pramuka", Some("Kepanduan"), false).await?;
    let futsal = insert_extracurricular(&pool, "Futsal", None, false).await?;
    let removed = insert_extracurricular(&pool, "Robotika", None, true).await?;
    for (extracurricular_id, day, start, end, place) in [
        (scouts, 6, "13:00", "14:00", Some("Aula")),
        (scouts, 6, "08:00", "10:00", Some("Lapangan")),
        (scouts, 2, "15:30", "17:00", None),
        (removed, 1, "08:00", "09:00", Some("Lab")),
    ] {
        sqlx::query(
            "INSERT INTO extracurricular_schedules
             (extracurricular_id, day_of_week, start_time, end_time, place)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(extracurricular_id)
        .bind(day)
        .bind(start)
        .bind(end)
        .bind(place)
        .execute(&pool)
        .await?;
    }

    let (status, body) = TestApp::new(pool)
        .internal(Method::GET, "/academic-public/summary", None)
        .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["data"]["extracurriculars"],
        json!([
            { "id": futsal, "name": "Futsal", "description": null, "schedules": [] },
            { "id": scouts, "name": "Pramuka", "description": "Kepanduan", "schedules": [
                { "dayOfWeek": 2, "startTime": "15:30", "endTime": "17:00", "place": null },
                { "dayOfWeek": 6, "startTime": "08:00", "endTime": "10:00", "place": "Lapangan" },
                { "dayOfWeek": 6, "startTime": "13:00", "endTime": "14:00", "place": "Aula" }
            ] }
        ])
    );
    Ok(())
}

#[test]
fn academic_public_openapi_registers_summary_path_and_schemas() {
    let mut doc = utoipa::openapi::OpenApi::default();
    academic_service::modules::merge_openapi(&mut doc);

    let path = doc.paths.paths.get("/academic-public/summary");
    assert!(path.is_some_and(|item| item.get.is_some()));

    let schemas = doc
        .components
        .as_ref()
        .map(|components| &components.schemas);
    for name in [
        "AcademicPublicSummaryDto",
        "AcademicPublicYearDto",
        "AcademicPublicGradeDto",
        "AcademicPublicSubjectGroupDto",
        "AcademicPublicSubjectDto",
        "AcademicPublicExtracurricularDto",
        "AcademicPublicScheduleDto",
    ] {
        assert!(
            schemas.is_some_and(|map| map.contains_key(name)),
            "missing OpenAPI schema {name}"
        );
    }
}
