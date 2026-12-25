mod common;

use std::time::Duration;

use axum::http::{Method, StatusCode};
use common::{TEST_PROVISIONING_TOKEN, TestHarness, TestResult, send_json};
use jiff::Timestamp;
use jiff::civil::{Date, date};
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use presence_service::clients::school_calendar::{
    HttpSchoolCalendar, SchoolCalendarPort, SchoolHoliday,
};
use presence_service::modules::daily_records::{PresenceDayStatus, judge_arrival};
use presence_service::modules::work_patterns::is_non_working_day;
use presence_service::state::PresenceState;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const MONDAY: Date = date(2026, 8, 17);

fn august(day: i8) -> Date {
    date(2026, 8, day)
}

fn morning(day: Date) -> Result<Timestamp, Box<dyn std::error::Error>> {
    Ok(jakarta_tz().to_timestamp(day.at(6, 45, 0, 0))?)
}

async fn seed_staff(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "WITH pattern AS (
           INSERT INTO work_patterns (name, is_default, grace_minutes) VALUES ('Reguler', true, 0)
           RETURNING id),
         days AS (
           INSERT INTO work_pattern_days (work_pattern_id, weekday, is_working_day, start_time, end_time)
           SELECT pattern.id, day, day BETWEEN 1 AND 5, '07:00', '14:00'
           FROM pattern, generate_series(0, 6) AS day)
         INSERT INTO presence_credentials (user_id, subject_type, code, status, issued_at)
         VALUES (gen_random_uuid(), 'EMPLOYEE', 'CARD-1', 'ACTIVE', '2026-01-01') RETURNING user_id",
    )
    .fetch_one(pool)
    .await
}

async fn add_staff_day(pool: &PgPool, day: Date, source: Option<Uuid>) -> TestResult {
    sqlx::query(
        "INSERT INTO non_working_days (date, name, source_calendar_id) VALUES ($1, 'Libur', $2)",
    )
    .bind(jiff_sqlx::Date::from(day))
    .bind(source)
    .execute(pool)
    .await?;
    Ok(())
}

async fn status_on(
    state: &PresenceState,
    user_id: Uuid,
    day: Date,
) -> Result<PresenceDayStatus, Box<dyn std::error::Error>> {
    let verdict = judge_arrival(state, user_id, day, morning(day)?).await?;
    Ok(verdict.status)
}

#[sqlx::test(migrations = "./migrations")]
async fn a_change_in_the_calendar_changes_the_status_of_the_day(pool: PgPool) -> TestResult {
    let user_id = seed_staff(&pool).await?;
    let harness = TestHarness::new(pool);
    let state = &harness.state;
    assert_eq!(
        status_on(state, user_id, MONDAY).await?,
        PresenceDayStatus::Present
    );

    let id = Uuid::new_v4();
    harness
        .calendar
        .set(vec![school_holiday(id, "HUT RI", MONDAY, MONDAY)]);
    assert_eq!(
        status_on(state, user_id, MONDAY).await?,
        PresenceDayStatus::NotExpected
    );

    harness
        .calendar
        .set(vec![school_holiday(id, "HUT RI", august(18), august(18))]);
    assert_eq!(
        status_on(state, user_id, MONDAY).await?,
        PresenceDayStatus::Present
    );
    assert_eq!(
        status_on(state, user_id, august(18)).await?,
        PresenceDayStatus::NotExpected
    );

    harness.calendar.set(Vec::new());
    assert_eq!(
        status_on(state, user_id, august(18)).await?,
        PresenceDayStatus::Present
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_long_holiday_covers_each_day_and_staff_days_still_count(pool: PgPool) -> TestResult {
    add_staff_day(&pool, august(24), None).await?;
    let harness = TestHarness::new(pool);
    let id = Uuid::new_v4();
    let long = school_holiday(id, "Libur Semester", date(2026, 7, 30), august(4));
    harness.calendar.set(vec![long]);
    for (day, off) in [
        (1, true),
        (3, true),
        (4, true),
        (5, false),
        (24, true),
        (25, false),
    ] {
        let found = is_non_working_day(&harness.state, august(day)).await?;
        assert_eq!(found, off, "day {day}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_copied_day_counts_until_its_entry_is_read_from_the_calendar(pool: PgPool) -> TestResult {
    let id = Uuid::new_v4();
    add_staff_day(&pool, MONDAY, Some(id)).await?;
    let harness = TestHarness::new(pool);
    assert!(is_non_working_day(&harness.state, MONDAY).await?);

    harness
        .calendar
        .set(vec![school_holiday(id, "HUT RI", august(18), august(18))]);
    assert!(!is_non_working_day(&harness.state, MONDAY).await?);
    assert!(is_non_working_day(&harness.state, august(18)).await?);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_list_shows_calendar_days_and_staff_days_together(pool: PgPool) -> TestResult {
    let entry = Uuid::new_v4();
    add_staff_day(&pool, august(18), Some(entry)).await?;
    add_staff_day(&pool, august(24), None).await?;
    let harness = TestHarness::new(pool);
    harness
        .identity
        .grant("employee", &["non-working-days.read"])
        .await;
    harness
        .calendar
        .set(vec![school_holiday(entry, "HUT RI", MONDAY, august(18))]);

    let get = |query: &'static str| {
        let uri = format!("/presence/non-working-days{query}");
        let router = harness.router.clone();
        async move { send_json(&router, Method::GET, &uri, Some("employee"), None, None).await }
    };
    let (status, body) = get("?dateFrom=2026-08-01&dateTo=2026-08-31").await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    let days = body["data"].as_array().ok_or("days")?;
    let dates: Vec<&str> = days.iter().filter_map(|day| day["date"].as_str()).collect();
    assert_eq!(dates, ["2026-08-17", "2026-08-18", "2026-08-24"]);
    assert_eq!(days[1]["name"], "HUT RI");
    assert_eq!(days[1]["id"], Value::Null);
    assert_eq!(days[1]["sourceCalendarId"], entry.to_string());
    assert!(days[2]["id"].is_string());
    assert_eq!(days[2]["sourceCalendarId"], Value::Null);
    assert_eq!(harness.calendar.call_count(), 1);

    for (query, code) in [
        ("", "INVALID_REQUEST"),
        (
            "?dateFrom=2026-01-01&dateTo=2027-01-02",
            "DATE_RANGE_TOO_LARGE",
        ),
        (
            "?dateFrom=2026-01-02&dateTo=2026-01-01",
            "END_DATE_BEFORE_START",
        ),
    ] {
        let (status, body) = get(query).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{query}");
        assert_eq!(body["code"], code, "{query}");
    }
    Ok(())
}

async fn working_days(harness: &TestHarness) -> Result<Value, Box<dyn std::error::Error>> {
    let uri = "/presence/daily-records/recap?year=2026&month=8";
    let (status, body) = send_json(
        &harness.router,
        Method::GET,
        uri,
        Some("employee"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    Ok(body["data"]["period"]["workingDays"].clone())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_closed_period_keeps_its_working_days(pool: PgPool) -> TestResult {
    seed_staff(&pool).await?;
    let harness = TestHarness::new(pool);
    let permissions = ["presence-records.read", "presence-periods.close"];
    harness.identity.grant("employee", &permissions).await;
    let independence = school_holiday(Uuid::new_v4(), "HUT RI", MONDAY, MONDAY);
    harness.calendar.set(vec![independence]);
    assert_eq!(working_days(&harness).await?, 20);
    assert_eq!(harness.calendar.call_count(), 1);

    let close = "/presence/periods/2026/8/close";
    let (status, body) = send_json(
        &harness.router,
        Method::POST,
        close,
        Some("employee"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK, "{body}");

    harness.calendar.set(Vec::new());
    assert_eq!(working_days(&harness).await?, 20);
    harness.calendar.set_fail_503(true);
    assert_eq!(working_days(&harness).await?, 20);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn without_the_calendar_nobody_is_marked_absent(pool: PgPool) -> TestResult {
    let user_id = seed_staff(&pool).await?;
    let harness = TestHarness::new(pool.clone());
    harness.calendar.set_fail_503(true);
    let status = status_on(&harness.state, user_id, MONDAY).await?;
    assert_eq!(status, PresenceDayStatus::Present);

    let staff = harness
        .identity
        .grant("employee", &["presence-records.read"])
        .await;
    assert_eq!(working_days(&harness).await?, Value::Null);

    harness
        .identity
        .grant("staff", &["leave-requests.create"])
        .await;
    let permit: Uuid = sqlx::query_scalar("SELECT id FROM leave_types WHERE code = 'PERMIT'")
        .fetch_one(&pool)
        .await?;
    let request = json!({
        "leaveTypeId": permit, "startDate": "2026-08-17", "endDate": "2026-08-18",
        "reason": "Keperluan keluarga"
    });
    let uri = "/presence/leave-requests";
    let (status, _) = send_json(
        &harness.router,
        Method::POST,
        uri,
        Some("staff"),
        None,
        Some(request),
    )
    .await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "asked by {staff}");
    Ok(())
}

async fn answer(server: &MockServer, response: ResponseTemplate) {
    Mock::given(method("GET"))
        .and(path("/academic-calendars/holidays"))
        .and(query_param("dateFrom", "2026-08-01"))
        .and(query_param("dateTo", "2026-08-31"))
        .and(header("x-provisioning-token", TEST_PROVISIONING_TOKEN))
        .respond_with(response)
        .mount(server)
        .await;
}

async fn ask(calendar: &HttpSchoolCalendar) -> Result<Vec<String>, AppError> {
    let days = calendar.holidays(august(1), august(31)).await?;
    Ok(days.into_iter().map(|day| day.title).collect())
}

#[tokio::test]
async fn the_calendar_is_kept_and_survives_an_outage() -> TestResult {
    let server = MockServer::start().await;
    let http = ServiceClient::build_http_client()?;
    let token = TEST_PROVISIONING_TOKEN.to_owned();
    let client = ServiceClient::new(http, token, Duration::from_secs(3));
    let kept = HttpSchoolCalendar::new(client.clone(), server.uri(), Duration::from_mins(1));
    let fresh = HttpSchoolCalendar::new(client, server.uri(), Duration::ZERO);

    answer(&server, ResponseTemplate::new(503)).await;
    assert!(ask(&fresh).await.is_err());
    server.reset().await;

    let day = json!({
        "id": Uuid::new_v4(), "title": "HUT RI", "startDate": "2026-08-17", "endDate": "2026-08-17"
    });
    let body = json!({ "statusCode": 200, "message": "Success", "data": [day] });
    answer(&server, ResponseTemplate::new(200).set_body_json(body)).await;
    for _ in 0..3 {
        assert_eq!(ask(&kept).await?, ["HUT RI"]);
    }
    let asked = server.received_requests().await.unwrap_or_default().len();
    assert_eq!(asked, 1);
    assert_eq!(ask(&fresh).await?, ["HUT RI"]);
    server.reset().await;

    answer(&server, ResponseTemplate::new(503)).await;
    assert_eq!(ask(&fresh).await?, ["HUT RI"]);
    Ok(())
}

fn school_holiday(id: Uuid, title: &str, start_date: Date, end_date: Date) -> SchoolHoliday {
    SchoolHoliday {
        id,
        title: title.to_owned(),
        start_date,
        end_date,
    }
}
