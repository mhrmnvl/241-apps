mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, NaiveDate, Utc};
use common::{
    TEST_PROVISIONING_TOKEN, TestHarness, TestResult, mock_introspect, mock_profiles_batch,
    send_json,
};
use platform_core::identity::Identity;
use presence_service::modules::work_patterns::{
    ResolvedPattern, count_working_days_in_month, is_non_working_day, load_expansion_context,
    resolve_for_user_and_date,
};
use presence_service::platform::profile_lookup::ProfileSummary;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn d(y: i32, m: u32, day: u32) -> Result<NaiveDate, Box<dyn std::error::Error>> {
    Ok(NaiveDate::from_ymd_opt(y, m, day).ok_or("invalid date")?)
}

fn make_super_admin_identity(user_id: Uuid) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        identifier: "super-admin".to_owned(),
        session_id: "sess-super".to_owned(),
        roles: vec!["SUPER_ADMIN".to_owned()],
        permissions: Vec::new(),
    }
}

fn profile(user_id: Uuid, identifier: &str, name: &str) -> ProfileSummary {
    ProfileSummary {
        user_id,
        identifier: identifier.to_owned(),
        is_active: true,
        name: name.to_owned(),
        avatar_storage_key: None,
    }
}

fn mon_fri_days_payload() -> Value {
    json!({
        "days": [
            { "weekday": 6, "isWorkingDay": false, "startTime": "00:00", "endTime": "00:00" },
            { "weekday": 5, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
            { "weekday": 4, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
            { "weekday": 3, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
            { "weekday": 2, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
            { "weekday": 1, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
            { "weekday": 0, "isWorkingDay": false, "startTime": "00:00", "endTime": "00:00" }
        ]
    })
}

async fn grant_all_work_pattern_perms(harness: &TestHarness, token: &str) {
    harness
        .identity
        .grant(
            token,
            &[
                "work-patterns.read",
                "work-patterns.create",
                "work-patterns.update",
                "work-patterns.delete",
                "non-working-days.read",
                "non-working-days.create",
                "non-working-days.update",
                "non-working-days.delete",
            ],
        )
        .await;
}

#[sqlx::test(migrations = "./migrations")]
async fn work_patterns_crud_enforces_single_default_delete_guards_and_ordering(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    grant_all_work_pattern_perms(&harness, "wp-all").await;

    let (bad_short, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-all"),
        None,
        Some(json!({ "name": "A", "graceMinutes": 10 })),
    )
    .await?;
    assert_eq!(bad_short, StatusCode::BAD_REQUEST);

    let (bad_long, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-all"),
        None,
        Some(json!({ "name": "x".repeat(101), "graceMinutes": 10 })),
    )
    .await?;
    assert_eq!(bad_long, StatusCode::BAD_REQUEST);

    let (bad_grace, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-all"),
        None,
        Some(json!({ "name": "Reguler", "graceMinutes": 121 })),
    )
    .await?;
    assert_eq!(bad_grace, StatusCode::BAD_REQUEST);

    let (s1, b1) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-all"),
        None,
        Some(json!({ "name": "  Reguler  ", "graceMinutes": 15, "isDefault": true })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(b1["data"]["name"], "Reguler");
    assert_eq!(b1["data"]["isDefault"], true);
    assert_eq!(b1["data"]["graceMinutes"], 15);
    let default_id = Uuid::parse_str(b1["data"]["id"].as_str().ok_or("id")?)?;

    let (dup_default_status, dup_default_body) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-all"),
        None,
        Some(json!({ "name": "Lain", "graceMinutes": 5, "isDefault": true })),
    )
    .await?;
    assert_eq!(dup_default_status, StatusCode::CONFLICT);
    assert_eq!(dup_default_body["code"], "DEFAULT_PATTERN_EXISTS");

    let (s2, b2) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-all"),
        None,
        Some(json!({ "name": "Kembar", "graceMinutes": 5 })),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);
    let p2_id = Uuid::parse_str(b2["data"]["id"].as_str().ok_or("p2")?)?;

    let (s3, b3) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-all"),
        None,
        Some(json!({ "name": "Kembar", "graceMinutes": 10 })),
    )
    .await?;
    assert_eq!(s3, StatusCode::CREATED);
    let p3_id = Uuid::parse_str(b3["data"]["id"].as_str().ok_or("p3")?)?;

    let (promote_conflict, promote_body) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/work-patterns/{p2_id}"),
        Some("wp-all"),
        None,
        Some(json!({ "isDefault": true })),
    )
    .await?;
    assert_eq!(promote_conflict, StatusCode::CONFLICT);
    assert_eq!(promote_body["code"], "DEFAULT_PATTERN_EXISTS");

    let (self_default_ok, self_default_body) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/work-patterns/{default_id}"),
        Some("wp-all"),
        None,
        Some(json!({ "name": "Reguler Utama", "isDefault": true })),
    )
    .await?;
    assert_eq!(self_default_ok, StatusCode::OK);
    assert_eq!(self_default_body["data"]["name"], "Reguler Utama");
    assert_eq!(self_default_body["data"]["isDefault"], true);

    let (del_def_status, del_def_body) = send_json(
        &harness.router,
        Method::DELETE,
        &format!("/presence/work-patterns/{default_id}"),
        Some("wp-all"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_def_status, StatusCode::CONFLICT);
    assert_eq!(del_def_body["code"], "CANNOT_DELETE_DEFAULT_PATTERN");

    let user_id = Uuid::new_v4();
    harness
        .profile_lookup
        .insert(profile(user_id, "EMP-1", "Siti"))
        .await;
    let (assign_s, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-pattern-assignments",
        Some("wp-all"),
        None,
        Some(json!({
            "userId": user_id,
            "workPatternId": p2_id,
            "effectiveFrom": "2026-08-01"
        })),
    )
    .await?;
    assert_eq!(assign_s, StatusCode::CREATED);

    let (del_used_status, del_used_body) = send_json(
        &harness.router,
        Method::DELETE,
        &format!("/presence/work-patterns/{p2_id}"),
        Some("wp-all"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_used_status, StatusCode::CONFLICT);
    assert_eq!(del_used_body["code"], "WORK_PATTERN_IN_USE");

    let (list_s, list_b) = send_json(
        &harness.router,
        Method::GET,
        "/presence/work-patterns",
        Some("wp-all"),
        None,
        None,
    )
    .await?;
    assert_eq!(list_s, StatusCode::OK);
    let rows = list_b["data"].as_array().ok_or("array")?;
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["id"], default_id.to_string());
    let mut kembar_ids = [p2_id, p3_id];
    kembar_ids.sort();
    assert_eq!(rows[1]["id"], kembar_ids[0].to_string());
    assert_eq!(rows[2]["id"], kembar_ids[1].to_string());

    let (del_ok, del_body) = send_json(
        &harness.router,
        Method::DELETE,
        &format!("/presence/work-patterns/{p3_id}"),
        Some("wp-all"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_ok, StatusCode::OK);
    assert_eq!(del_body["data"]["id"], p3_id.to_string());

    let deleted_at: Option<DateTime<Utc>> =
        sqlx::query_scalar("SELECT deleted_at FROM work_patterns WHERE id = $1")
            .bind(p3_id)
            .fetch_one(&pool)
            .await?;
    assert!(deleted_at.is_some());

    let (missing_patch, _) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/work-patterns/{p3_id}"),
        Some("wp-all"),
        None,
        Some(json!({ "name": "Hantu" })),
    )
    .await?;
    assert_eq!(missing_patch, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_default_pattern_creation_allows_only_one(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool);
    grant_all_work_pattern_perms(&harness, "wp-race").await;

    let (r1, r2) = tokio::join!(
        send_json(
            &harness.router,
            Method::POST,
            "/presence/work-patterns",
            Some("wp-race"),
            None,
            Some(json!({ "name": "Default Satu", "graceMinutes": 5, "isDefault": true })),
        ),
        send_json(
            &harness.router,
            Method::POST,
            "/presence/work-patterns",
            Some("wp-race"),
            None,
            Some(json!({ "name": "Default Dua", "graceMinutes": 10, "isDefault": true })),
        ),
    );
    let (s1, b1) = r1?;
    let (s2, b2) = r2?;
    let mut statuses = [s1, s2];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::CREATED, StatusCode::CONFLICT]);
    let conflict_body = if s1 == StatusCode::CONFLICT { b1 } else { b2 };
    assert_eq!(conflict_body["code"], "DEFAULT_PATTERN_EXISTS");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn replace_pattern_days_validates_and_atomically_replaces_all_seven_rows(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    grant_all_work_pattern_perms(&harness, "wp-days").await;

    let (_, created) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-days"),
        None,
        Some(json!({ "name": "Guru", "graceMinutes": 15 })),
    )
    .await?;
    let pattern_id = Uuid::parse_str(created["data"]["id"].as_str().ok_or("id")?)?;

    let (bad_len_s, bad_len_b) = send_json(
        &harness.router,
        Method::PUT,
        &format!("/presence/work-patterns/{pattern_id}/days"),
        Some("wp-days"),
        None,
        Some(json!({
            "days": [
                { "weekday": 1, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" }
            ]
        })),
    )
    .await?;
    assert_eq!(bad_len_s, StatusCode::CONFLICT);
    assert_eq!(bad_len_b["code"], "INVALID_WEEKDAYS");

    let (dup_day_s, dup_day_b) = send_json(
        &harness.router,
        Method::PUT,
        &format!("/presence/work-patterns/{pattern_id}/days"),
        Some("wp-days"),
        None,
        Some(json!({
            "days": [
                { "weekday": 0, "isWorkingDay": false, "startTime": "00:00", "endTime": "00:00" },
                { "weekday": 1, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 2, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 3, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 4, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 5, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 5, "isWorkingDay": false, "startTime": "00:00", "endTime": "00:00" }
            ]
        })),
    )
    .await?;
    assert_eq!(dup_day_s, StatusCode::CONFLICT);
    assert_eq!(dup_day_b["code"], "INVALID_WEEKDAYS");

    let (bad_hhmm_s, _) = send_json(
        &harness.router,
        Method::PUT,
        &format!("/presence/work-patterns/{pattern_id}/days"),
        Some("wp-days"),
        None,
        Some(json!({
            "days": [
                { "weekday": 0, "isWorkingDay": false, "startTime": "00:00", "endTime": "00:00" },
                { "weekday": 1, "isWorkingDay": true, "startTime": "24:00", "endTime": "14:00" },
                { "weekday": 2, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 3, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 4, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 5, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 6, "isWorkingDay": false, "startTime": "00:00", "endTime": "00:00" }
            ]
        })),
    )
    .await?;
    assert_eq!(bad_hhmm_s, StatusCode::BAD_REQUEST);

    let (bad_range_s, bad_range_b) = send_json(
        &harness.router,
        Method::PUT,
        &format!("/presence/work-patterns/{pattern_id}/days"),
        Some("wp-days"),
        None,
        Some(json!({
            "days": [
                { "weekday": 0, "isWorkingDay": false, "startTime": "00:00", "endTime": "00:00" },
                { "weekday": 1, "isWorkingDay": true, "startTime": "07:00", "endTime": "07:00" },
                { "weekday": 2, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 3, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 4, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 5, "isWorkingDay": true, "startTime": "07:00", "endTime": "14:00" },
                { "weekday": 6, "isWorkingDay": false, "startTime": "00:00", "endTime": "00:00" }
            ]
        })),
    )
    .await?;
    assert_eq!(bad_range_s, StatusCode::CONFLICT);
    assert_eq!(bad_range_b["code"], "INVALID_TIME_RANGE");

    let (ok_s, ok_b) = send_json(
        &harness.router,
        Method::PUT,
        &format!("/presence/work-patterns/{pattern_id}/days"),
        Some("wp-days"),
        None,
        Some(mon_fri_days_payload()),
    )
    .await?;
    assert_eq!(ok_s, StatusCode::OK);
    let days = ok_b["data"].as_array().ok_or("days")?;
    assert_eq!(days.len(), 7);
    for (idx, day) in days.iter().enumerate() {
        assert_eq!(day["weekday"], idx);
    }

    let (ok2_s, ok2_b) = send_json(
        &harness.router,
        Method::PUT,
        &format!("/presence/work-patterns/{pattern_id}/days"),
        Some("wp-days"),
        None,
        Some(json!({
            "days": [
                { "weekday": 0, "isWorkingDay": false, "startTime": "00:00", "endTime": "00:00" },
                { "weekday": 1, "isWorkingDay": true, "startTime": "07:15", "endTime": "15:00" },
                { "weekday": 2, "isWorkingDay": true, "startTime": "07:15", "endTime": "15:00" },
                { "weekday": 3, "isWorkingDay": true, "startTime": "07:15", "endTime": "15:00" },
                { "weekday": 4, "isWorkingDay": true, "startTime": "07:15", "endTime": "15:00" },
                { "weekday": 5, "isWorkingDay": true, "startTime": "07:15", "endTime": "11:30" },
                { "weekday": 6, "isWorkingDay": true, "startTime": "07:15", "endTime": "12:00" }
            ]
        })),
    )
    .await?;
    assert_eq!(ok2_s, StatusCode::OK);
    assert_eq!(ok2_b["data"][6]["isWorkingDay"], true);
    assert_eq!(ok2_b["data"][1]["startTime"], "07:15");

    let row_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM work_pattern_days WHERE work_pattern_id = $1")
            .bind(pattern_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(row_count, 7);

    let (missing_s, _) = send_json(
        &harness.router,
        Method::PUT,
        &format!("/presence/work-patterns/{}/days", Uuid::new_v4()),
        Some("wp-days"),
        None,
        Some(mon_fri_days_payload()),
    )
    .await?;
    assert_eq!(missing_s, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assignments_resolve_pre_tx_close_prior_open_and_list_filtered(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    grant_all_work_pattern_perms(&harness, "wp-assign").await;

    let (_, p1) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-assign"),
        None,
        Some(json!({ "name": "Pola Pagi", "graceMinutes": 10 })),
    )
    .await?;
    let p1_id = Uuid::parse_str(p1["data"]["id"].as_str().ok_or("p1")?)?;

    let (_, p2) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-assign"),
        None,
        Some(json!({ "name": "Pola Siang", "graceMinutes": 5 })),
    )
    .await?;
    let p2_id = Uuid::parse_str(p2["data"]["id"].as_str().ok_or("p2")?)?;

    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    harness
        .profile_lookup
        .insert(profile(u1, "EMP-10", "Ahmad"))
        .await;

    harness.profile_lookup.set_fail_503(true);
    let (outage_s, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-pattern-assignments",
        Some("wp-assign"),
        None,
        Some(json!({
            "userId": u1,
            "workPatternId": p1_id,
            "effectiveFrom": "2026-08-01"
        })),
    )
    .await?;
    assert_eq!(outage_s, StatusCode::SERVICE_UNAVAILABLE);
    let count_after_503: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM work_pattern_assignments")
        .fetch_one(&pool)
        .await?;
    assert_eq!(count_after_503, 0);
    harness.profile_lookup.set_fail_503(false);

    let (a1_s, a1_b) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-pattern-assignments",
        Some("wp-assign"),
        None,
        Some(json!({
            "userId": u1,
            "workPatternId": p1_id,
            "effectiveFrom": "2026-08-01"
        })),
    )
    .await?;
    assert_eq!(a1_s, StatusCode::CREATED);
    let a1_id = Uuid::parse_str(a1_b["data"]["id"].as_str().ok_or("a1")?)?;
    assert_eq!(a1_b["data"]["patternName"], "Pola Pagi");
    assert_eq!(a1_b["data"]["effectiveFrom"], "2026-08-01");
    assert!(a1_b["data"]["effectiveTo"].is_null());
    assert_eq!(a1_b["data"]["holder"]["identifier"], "EMP-10");
    assert_eq!(a1_b["data"]["holder"]["displayName"], "Ahmad");

    let (a2_s, a2_b) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-pattern-assignments",
        Some("wp-assign"),
        None,
        Some(json!({
            "userId": u1,
            "workPatternId": p2_id,
            "effectiveFrom": "2026-09-01T00:00:00.000Z"
        })),
    )
    .await?;
    assert_eq!(a2_s, StatusCode::CREATED);
    let a2_id = Uuid::parse_str(a2_b["data"]["id"].as_str().ok_or("a2")?)?;
    assert_eq!(a2_b["data"]["effectiveFrom"], "2026-09-01");

    let (a3_s, a3_b) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-pattern-assignments",
        Some("wp-assign"),
        None,
        Some(json!({
            "userId": u2,
            "workPatternId": p1_id,
            "effectiveFrom": "2026-09-01"
        })),
    )
    .await?;
    assert_eq!(a3_s, StatusCode::CREATED);
    let a3_id = Uuid::parse_str(a3_b["data"]["id"].as_str().ok_or("a3")?)?;
    assert_eq!(a3_b["data"]["holder"]["identifier"], "");
    assert!(a3_b["data"]["holder"]["displayName"].is_null());

    let (list_u1_s, list_u1_b) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/work-pattern-assignments?userId={u1}"),
        Some("wp-assign"),
        None,
        None,
    )
    .await?;
    assert_eq!(list_u1_s, StatusCode::OK);
    let u1_rows = list_u1_b["data"].as_array().ok_or("u1_rows")?;
    assert_eq!(u1_rows.len(), 2);
    assert_eq!(u1_rows[0]["id"], a2_id.to_string());
    assert!(u1_rows[0]["effectiveTo"].is_null());
    assert_eq!(u1_rows[1]["id"], a1_id.to_string());
    assert_eq!(u1_rows[1]["effectiveTo"], "2026-08-31");

    let (list_all_s, list_all_b) = send_json(
        &harness.router,
        Method::GET,
        "/presence/work-pattern-assignments",
        Some("wp-assign"),
        None,
        None,
    )
    .await?;
    assert_eq!(list_all_s, StatusCode::OK);
    let all_rows = list_all_b["data"].as_array().ok_or("all_rows")?;
    assert_eq!(all_rows.len(), 3);
    let mut sep_ids = [a2_id, a3_id];
    sep_ids.sort();
    assert_eq!(all_rows[0]["id"], sep_ids[0].to_string());
    assert_eq!(all_rows[1]["id"], sep_ids[1].to_string());
    assert_eq!(all_rows[2]["id"], a1_id.to_string());

    let (missing_pat_s, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-pattern-assignments",
        Some("wp-assign"),
        None,
        Some(json!({
            "userId": u1,
            "workPatternId": Uuid::new_v4(),
            "effectiveFrom": "2026-10-01"
        })),
    )
    .await?;
    assert_eq!(missing_pat_s, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn non_working_days_bulk_range_patch_and_delete_follow_contract(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    grant_all_work_pattern_perms(&harness, "nwd-all").await;

    let too_many: Vec<Value> = (0..401)
        .map(|i| json!({ "date": format!("2026-01-{:02}", (i % 28) + 1), "name": "H" }))
        .collect();
    let (over_s, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/non-working-days/bulk",
        Some("nwd-all"),
        None,
        Some(json!({ "days": too_many })),
    )
    .await?;
    assert_eq!(over_s, StatusCode::BAD_REQUEST);

    let (empty_s, empty_b) = send_json(
        &harness.router,
        Method::POST,
        "/presence/non-working-days/bulk",
        Some("nwd-all"),
        None,
        Some(json!({ "days": [] })),
    )
    .await?;
    assert_eq!(empty_s, StatusCode::CREATED);
    assert_eq!(empty_b["data"], json!({ "imported": 0, "skipped": 0 }));

    let cal_id = Uuid::new_v4();
    let (bulk1_s, bulk1_b) = send_json(
        &harness.router,
        Method::POST,
        "/presence/non-working-days/bulk",
        Some("nwd-all"),
        None,
        Some(json!({
            "days": [
                { "date": "2026-08-17", "name": "HUT RI ke-81", "sourceCalendarId": cal_id },
                { "date": "2026-08-17T00:00:00.000Z", "name": "Duplikat Dalam Payload" },
                { "date": "2026-08-20", "name": "Cuti Bersama" }
            ]
        })),
    )
    .await?;
    assert_eq!(bulk1_s, StatusCode::CREATED);
    assert_eq!(bulk1_b["data"], json!({ "imported": 2, "skipped": 1 }));

    let (bulk2_s, bulk2_b) = send_json(
        &harness.router,
        Method::POST,
        "/presence/non-working-days/bulk",
        Some("nwd-all"),
        None,
        Some(json!({
            "days": [
                { "date": "2026-08-17", "name": "Sudah Ada" },
                { "date": "2026-09-04", "name": "Maulid Nabi" }
            ]
        })),
    )
    .await?;
    assert_eq!(bulk2_s, StatusCode::CREATED);
    assert_eq!(bulk2_b["data"], json!({ "imported": 1, "skipped": 1 }));

    let (list_s, list_b) = send_json(
        &harness.router,
        Method::GET,
        "/presence/non-working-days?from=2026-08-01&to=2026-08-31",
        Some("nwd-all"),
        None,
        None,
    )
    .await?;
    assert_eq!(list_s, StatusCode::OK);
    let items = list_b["data"].as_array().ok_or("items")?;
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["date"], "2026-08-17");
    assert_eq!(items[0]["name"], "HUT RI ke-81");
    assert_eq!(items[0]["sourceCalendarId"], cal_id.to_string());
    assert_eq!(items[1]["date"], "2026-08-20");

    let aug17_id = Uuid::parse_str(items[0]["id"].as_str().ok_or("id")?)?;
    let aug20_id = Uuid::parse_str(items[1]["id"].as_str().ok_or("id2")?)?;

    let (bad_rename_s, _) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/non-working-days/{aug17_id}"),
        Some("nwd-all"),
        None,
        Some(json!({ "name": "A" })),
    )
    .await?;
    assert_eq!(bad_rename_s, StatusCode::BAD_REQUEST);

    let (rename_s, rename_b) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/non-working-days/{aug17_id}"),
        Some("nwd-all"),
        None,
        Some(json!({ "name": "Hari Kemerdekaan RI" })),
    )
    .await?;
    assert_eq!(rename_s, StatusCode::OK);
    assert_eq!(rename_b["data"]["name"], "Hari Kemerdekaan RI");
    assert_eq!(rename_b["data"]["date"], "2026-08-17");

    let (del_s, del_b) = send_json(
        &harness.router,
        Method::DELETE,
        &format!("/presence/non-working-days/{aug20_id}"),
        Some("nwd-all"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_s, StatusCode::OK);
    assert_eq!(del_b["data"]["id"], aug20_id.to_string());
    assert_eq!(del_b["data"]["date"], "2026-08-20");
    assert_eq!(del_b["data"]["name"], "Cuti Bersama");

    let (del_again_s, _) = send_json(
        &harness.router,
        Method::DELETE,
        &format!("/presence/non-working-days/{aug20_id}"),
        Some("nwd-all"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_again_s, StatusCode::NOT_FOUND);

    let (reimport_s, reimport_b) = send_json(
        &harness.router,
        Method::POST,
        "/presence/non-working-days/bulk",
        Some("nwd-all"),
        None,
        Some(json!({
            "days": [{ "date": "2026-08-20", "name": "Cuti Baru" }]
        })),
    )
    .await?;
    assert_eq!(reimport_s, StatusCode::CREATED);
    assert_eq!(reimport_b["data"], json!({ "imported": 1, "skipped": 0 }));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn facades_resolve_pattern_expansion_context_and_count_working_days_accurately(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    grant_all_work_pattern_perms(&harness, "wp-fac").await;
    let user_id = Uuid::new_v4();
    harness
        .profile_lookup
        .insert(profile(user_id, "EMP-7", "Budi"))
        .await;

    assert_eq!(count_working_days_in_month(&pool, 2026, 8).await?, 0);
    assert_eq!(
        resolve_for_user_and_date(&pool, user_id, d(2026, 8, 10)?).await?,
        ResolvedPattern {
            work_pattern_id: None,
            pattern_name: None,
            is_working_day: true,
            start_time: None,
            end_time: None,
            grace_minutes: 0,
        }
    );

    let (_, def_b) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-fac"),
        None,
        Some(json!({ "name": "Default Sen-Jum", "graceMinutes": 10, "isDefault": true })),
    )
    .await?;
    let def_id = Uuid::parse_str(def_b["data"]["id"].as_str().ok_or("def")?)?;
    send_json(
        &harness.router,
        Method::PUT,
        &format!("/presence/work-patterns/{def_id}/days"),
        Some("wp-fac"),
        None,
        Some(mon_fri_days_payload()),
    )
    .await?;

    assert_eq!(count_working_days_in_month(&pool, 2026, 8).await?, 21);

    let (_, sat_b) = send_json(
        &harness.router,
        Method::POST,
        "/presence/work-patterns",
        Some("wp-fac"),
        None,
        Some(json!({ "name": "Shift Sabtu", "graceMinutes": 5 })),
    )
    .await?;
    let sat_id = Uuid::parse_str(sat_b["data"]["id"].as_str().ok_or("sat")?)?;
    send_json(
        &harness.router,
        Method::PUT,
        &format!("/presence/work-patterns/{sat_id}/days"),
        Some("wp-fac"),
        None,
        Some(json!({
            "days": [
                { "weekday": 0, "isWorkingDay": false, "startTime": "00:00", "endTime": "00:00" },
                { "weekday": 1, "isWorkingDay": true, "startTime": "08:00", "endTime": "16:00" },
                { "weekday": 2, "isWorkingDay": true, "startTime": "08:00", "endTime": "16:00" },
                { "weekday": 3, "isWorkingDay": true, "startTime": "08:00", "endTime": "16:00" },
                { "weekday": 4, "isWorkingDay": true, "startTime": "08:00", "endTime": "16:00" },
                { "weekday": 5, "isWorkingDay": true, "startTime": "08:00", "endTime": "16:00" },
                { "weekday": 6, "isWorkingDay": true, "startTime": "08:00", "endTime": "12:00" }
            ]
        })),
    )
    .await?;

    send_json(
        &harness.router,
        Method::POST,
        "/presence/work-pattern-assignments",
        Some("wp-fac"),
        None,
        Some(json!({
            "userId": user_id,
            "workPatternId": sat_id,
            "effectiveFrom": "2026-08-15"
        })),
    )
    .await?;

    send_json(
        &harness.router,
        Method::POST,
        "/presence/non-working-days/bulk",
        Some("wp-fac"),
        None,
        Some(json!({
            "days": [
                { "date": "2026-08-16", "name": "Libur Hari Minggu" },
                { "date": "2026-08-17", "name": "HUT RI" }
            ]
        })),
    )
    .await?;

    assert_eq!(count_working_days_in_month(&pool, 2026, 8).await?, 20);
    assert!(is_non_working_day(&pool, d(2026, 8, 16)?).await?);
    assert!(!is_non_working_day(&pool, d(2026, 8, 18)?).await?);

    let before_switch = resolve_for_user_and_date(&pool, user_id, d(2026, 8, 14)?).await?;
    assert_eq!(before_switch.work_pattern_id, Some(def_id));
    assert_eq!(before_switch.start_time.as_deref(), Some("07:00"));
    assert!(before_switch.is_working_day);

    let sat_before_switch = resolve_for_user_and_date(&pool, user_id, d(2026, 8, 8)?).await?;
    assert_eq!(sat_before_switch.work_pattern_id, Some(def_id));
    assert!(!sat_before_switch.is_working_day);

    let sat_after_switch = resolve_for_user_and_date(&pool, user_id, d(2026, 8, 15)?).await?;
    assert_eq!(sat_after_switch.work_pattern_id, Some(sat_id));
    assert!(sat_after_switch.is_working_day);
    assert_eq!(sat_after_switch.start_time.as_deref(), Some("08:00"));

    let ctx = load_expansion_context(&pool, user_id, d(2026, 8, 8)?, d(2026, 8, 18)?).await?;
    assert!(!ctx.resolve_is_working_day(d(2026, 8, 8)?));
    assert!(!ctx.resolve_is_working_day(d(2026, 8, 9)?));
    assert!(ctx.resolve_is_working_day(d(2026, 8, 14)?));
    assert!(ctx.resolve_is_working_day(d(2026, 8, 15)?));
    assert!(!ctx.resolve_is_working_day(d(2026, 8, 16)?));
    assert!(!ctx.resolve_is_working_day(d(2026, 8, 17)?));
    assert!(ctx.resolve_is_working_day(d(2026, 8, 18)?));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn work_patterns_enforce_rbac_and_wiremock_pre_tx_lookup(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let denied_id = Uuid::new_v4();
    mock_profiles_batch(&mock).await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(header("x-provisioning-token", TEST_PROVISIONING_TOKEN))
        .and(body_json(json!({ "token": "super-tok" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": admin_id.to_string(),
                "identifier": "super",
                "sessionId": "sess-s",
                "roles": ["SUPER_ADMIN"],
                "permissions": []
            }
        })))
        .mount(&mock)
        .await;
    mock_introspect(&mock, "denied-tok", denied_id, &[]).await;

    let app = common::make_app(pool.clone(), &mock.uri())?;
    let fake_id = Uuid::new_v4();
    let checks = [
        (Method::GET, "/presence/work-patterns", None),
        (
            Method::POST,
            "/presence/work-patterns",
            Some(json!({ "name": "Test", "graceMinutes": 0 })),
        ),
        (
            Method::PATCH,
            &format!("/presence/work-patterns/{fake_id}"),
            Some(json!({ "name": "Test" })),
        ),
        (
            Method::DELETE,
            &format!("/presence/work-patterns/{fake_id}"),
            None,
        ),
        (
            Method::PUT,
            &format!("/presence/work-patterns/{fake_id}/days"),
            Some(mon_fri_days_payload()),
        ),
        (Method::GET, "/presence/work-pattern-assignments", None),
        (
            Method::POST,
            "/presence/work-pattern-assignments",
            Some(json!({
                "userId": Uuid::new_v4(),
                "workPatternId": fake_id,
                "effectiveFrom": "2026-08-01"
            })),
        ),
        (Method::GET, "/presence/non-working-days", None),
        (
            Method::POST,
            "/presence/non-working-days/bulk",
            Some(json!({ "days": [] })),
        ),
        (
            Method::PATCH,
            &format!("/presence/non-working-days/{fake_id}"),
            Some(json!({ "name": "Libur" })),
        ),
        (
            Method::DELETE,
            &format!("/presence/non-working-days/{fake_id}"),
            None,
        ),
    ];

    for (m, uri, body) in &checks {
        let (unauth, _) = send_json(&app, m.clone(), uri, None, None, body.clone()).await?;
        assert_eq!(unauth, StatusCode::UNAUTHORIZED, "{m} {uri}");
        let (forb, _) =
            send_json(&app, m.clone(), uri, Some("denied-tok"), None, body.clone()).await?;
        assert_eq!(forb, StatusCode::FORBIDDEN, "{m} {uri}");
    }

    let harness = TestHarness::new(pool);
    harness.identity.grant("denied", &[]).await;
    harness
        .identity
        .insert("super-tok", make_super_admin_identity(admin_id))
        .await;
    for (m, uri, body) in &checks {
        let (forb, _) = send_json(
            &harness.router,
            m.clone(),
            uri,
            Some("denied"),
            None,
            body.clone(),
        )
        .await?;
        assert_eq!(forb, StatusCode::FORBIDDEN, "{m} {uri}");
    }

    let (sup_get, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/work-patterns",
        Some("super-tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(sup_get, StatusCode::OK);

    let wiremock_user = Uuid::new_v4();
    let (pat_s, pat_b) = send_json(
        &app,
        Method::POST,
        "/presence/work-patterns",
        Some("super-tok"),
        None,
        Some(json!({ "name": "Wiremock Pola", "graceMinutes": 5 })),
    )
    .await?;
    assert_eq!(pat_s, StatusCode::CREATED);
    let pat_id = Uuid::parse_str(pat_b["data"]["id"].as_str().ok_or("id")?)?;

    let (assign_s, assign_b) = send_json(
        &app,
        Method::POST,
        "/presence/work-pattern-assignments",
        Some("super-tok"),
        None,
        Some(json!({
            "userId": wiremock_user,
            "workPatternId": pat_id,
            "effectiveFrom": "2026-08-01"
        })),
    )
    .await?;
    assert_eq!(assign_s, StatusCode::CREATED);
    assert_eq!(assign_b["data"]["holder"]["displayName"], "Pengguna 0");
    assert_eq!(assign_b["data"]["holder"]["identifier"], "usr-0000");

    let (bulk_s, bulk_b) = send_json(
        &app,
        Method::POST,
        "/presence/non-working-days/bulk",
        Some("super-tok"),
        None,
        Some(json!({ "days": [{ "date": "2026-12-25", "name": "Natal" }] })),
    )
    .await?;
    assert_eq!(bulk_s, StatusCode::CREATED);
    assert_eq!(bulk_b["data"], json!({ "imported": 1, "skipped": 0 }));
    Ok(())
}
