mod common;

use axum::http::{Method, StatusCode};
use common::{TEST_PROVISIONING_TOKEN, TestHarness, TestResult, send_json};
use jiff::civil::Date;
use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct EmployeeMonthlyPresenceSummary {
    user_id: Uuid,
    present_days: i32,
    absent_days: i32,
    late_count: i32,
    late_minutes: i32,
    early_leave_count: i32,
    leave_days: i32,
    official_duty_days: i32,
}

fn d(y: i16, m: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Ok(Date::new(y, m, day)?)
}

#[sqlx::test(migrations = "./migrations")]
async fn by_users_validates_token_accepts_iso_and_date_and_omits_missing(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    let u_missing = Uuid::new_v4();
    let date = d(2026, 8, 10)?;

    sqlx::query(
        "INSERT INTO daily_presences (user_id, subject_type, date, check_in_at, status, late_minutes) \
         VALUES ($1, 'STUDENT', $2, '2026-08-10T00:05:00Z', 'LATE', 5), \
                ($3, 'STUDENT', $2, NULL, 'ABSENT', 0)",
    )
    .bind(u1)
    .bind(jiff_sqlx::Date::from(date))
    .bind(u2)
    .execute(&pool)
    .await?;

    let (no_tok, _) = send_json(
        &harness.router,
        Method::POST,
        "/daily-presences/by-users",
        None,
        None,
        Some(json!({ "userIds": [u1], "date": "2026-08-10" })),
    )
    .await?;
    assert_eq!(no_tok, StatusCode::UNAUTHORIZED);

    let (bad_tok, _) = send_json(
        &harness.router,
        Method::POST,
        "/daily-presences/by-users",
        None,
        Some("wrong-token"),
        Some(json!({ "userIds": [u1], "date": "2026-08-10" })),
    )
    .await?;
    assert_eq!(bad_tok, StatusCode::UNAUTHORIZED);

    let (empty_st, empty_body) = send_json(
        &harness.router,
        Method::POST,
        "/daily-presences/by-users",
        None,
        Some(TEST_PROVISIONING_TOKEN),
        Some(json!({ "userIds": [], "date": "2026-08-10" })),
    )
    .await?;
    assert_eq!(empty_st, StatusCode::OK);
    assert_eq!(empty_body["data"], json!([]));

    let too_many: Vec<Uuid> = (0..1001).map(|_| Uuid::new_v4()).collect();
    let (over_st, _) = send_json(
        &harness.router,
        Method::POST,
        "/daily-presences/by-users",
        None,
        Some(TEST_PROVISIONING_TOKEN),
        Some(json!({ "userIds": too_many, "date": "2026-08-10" })),
    )
    .await?;
    assert_eq!(over_st, StatusCode::BAD_REQUEST);

    for raw_date in ["2026-08-10T00:00:00.000Z", "2026-08-10"] {
        let (st, body) = send_json(
            &harness.router,
            Method::POST,
            "/daily-presences/by-users",
            None,
            Some(TEST_PROVISIONING_TOKEN),
            Some(json!({ "userIds": [u1, u2, u_missing], "date": raw_date })),
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        let rows = body["data"].as_array().ok_or("array")?;
        assert_eq!(rows.len(), 2);
        let found_u1 = rows
            .iter()
            .find(|r| r["userId"] == u1.to_string())
            .ok_or("u1 row")?;
        assert_eq!(found_u1["status"], "LATE");
        assert_eq!(found_u1["lateMinutes"], 5);
        assert_eq!(found_u1["checkInAt"], "2026-08-10T00:05:00Z");
        assert!(rows.iter().all(|r| r["userId"] != u_missing.to_string()));
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn monthly_summary_matches_employee_service_contract_and_preserves_order(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let u1 = Uuid::new_v4();
    let u_zero = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO daily_presences (user_id, subject_type, date, status, late_minutes, early_leave_minutes, deleted_at) \
         VALUES ($1, 'EMPLOYEE', $2, 'PRESENT', 0, 0, NULL), \
                ($1, 'EMPLOYEE', $3, 'LATE', 15, 10, NULL), \
                ($1, 'EMPLOYEE', $4, 'ABSENT', 0, 0, NULL), \
                ($1, 'EMPLOYEE', $5, 'ON_LEAVE', 0, 0, NULL), \
                ($1, 'EMPLOYEE', $6, 'OFFICIAL_DUTY', 0, 0, NULL), \
                ($1, 'EMPLOYEE', $7, 'NOT_EXPECTED', 0, 0, NULL), \
                ($1, 'EMPLOYEE', $8, 'ABSENT', 0, 0, NULL), \
                ($1, 'EMPLOYEE', $9, 'LATE', 99, 10, NULL), \
                ($1, 'EMPLOYEE', $10, 'ABSENT', 0, 0, now())",
    )
    .bind(u1)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 3)?))
    .bind(jiff_sqlx::Date::from(d(2026, 8, 4)?))
    .bind(jiff_sqlx::Date::from(d(2026, 8, 5)?))
    .bind(jiff_sqlx::Date::from(d(2026, 8, 6)?))
    .bind(jiff_sqlx::Date::from(d(2026, 8, 7)?))
    .bind(jiff_sqlx::Date::from(d(2026, 8, 9)?))
    .bind(jiff_sqlx::Date::from(d(2026, 7, 31)?))
    .bind(jiff_sqlx::Date::from(d(2026, 9, 1)?))
    .bind(jiff_sqlx::Date::from(d(2026, 8, 12)?))
    .execute(&pool)
    .await?;

    let (no_tok, _) = send_json(
        &harness.router,
        Method::POST,
        "/daily-presences/monthly-summary",
        None,
        None,
        Some(json!({ "userIds": [u1], "year": 2026, "month": 8 })),
    )
    .await?;
    assert_eq!(no_tok, StatusCode::UNAUTHORIZED);

    let (empty_st, empty_body) = send_json(
        &harness.router,
        Method::POST,
        "/daily-presences/monthly-summary",
        None,
        Some(TEST_PROVISIONING_TOKEN),
        Some(json!({ "userIds": [], "year": 2026, "month": 8 })),
    )
    .await?;
    assert_eq!(empty_st, StatusCode::OK);
    assert_eq!(empty_body["data"], json!([]));

    let too_many: Vec<Uuid> = (0..1001).map(|_| Uuid::new_v4()).collect();
    let (over_st, _) = send_json(
        &harness.router,
        Method::POST,
        "/daily-presences/monthly-summary",
        None,
        Some(TEST_PROVISIONING_TOKEN),
        Some(json!({ "userIds": too_many, "year": 2026, "month": 8 })),
    )
    .await?;
    assert_eq!(over_st, StatusCode::BAD_REQUEST);

    let (st, body) = send_json(
        &harness.router,
        Method::POST,
        "/daily-presences/monthly-summary",
        None,
        Some(TEST_PROVISIONING_TOKEN),
        Some(json!({ "userIds": [u_zero, u1, u_zero], "year": 2026, "month": 8 })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let parsed: Vec<EmployeeMonthlyPresenceSummary> = serde_json::from_value(body["data"].clone())?;
    assert_eq!(
        parsed,
        vec![
            EmployeeMonthlyPresenceSummary {
                user_id: u_zero,
                present_days: 0,
                absent_days: 0,
                late_count: 0,
                late_minutes: 0,
                early_leave_count: 0,
                leave_days: 0,
                official_duty_days: 0,
            },
            EmployeeMonthlyPresenceSummary {
                user_id: u1,
                present_days: 2,
                absent_days: 1,
                late_count: 1,
                late_minutes: 15,
                early_leave_count: 1,
                leave_days: 1,
                official_duty_days: 1,
            },
        ]
    );
    Ok(())
}
