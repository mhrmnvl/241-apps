use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::CACHE_CONTROL;
use axum::http::{Request, StatusCode};
use jiff::{Timestamp, ToSpan};
use portal_service::app::build_router;
use portal_service::clients::school_snapshot::{SchoolSnapshot, SchoolSnapshotPort};
use portal_service::config::PortalConfig;
use portal_service::state::PortalState;
use serde_json::{Value, json};
use service_kit::time::{jakarta_tz, today_jakarta};
use tower::ServiceExt;

type TestError = Box<dyn std::error::Error>;

struct SchoolAt(Option<(f64, f64)>);

#[async_trait]
impl SchoolSnapshotPort for SchoolAt {
    async fn get_snapshot(&self) -> SchoolSnapshot {
        let (latitude, longitude) = self.0.unzip();
        let school = json!({ "name": "School", "latitude": latitude, "longitude": longitude });
        SchoolSnapshot {
            identity: serde_json::from_value(school).ok(),
            academic: None,
            employee: None,
            student: None,
            synced_at: Timestamp::now(),
        }
    }
}

async fn portal_at(place: Option<(f64, f64)>) -> Result<Router, TestError> {
    let env = HashMap::from([
        ("DATABASE_URL", std::env::var("DATABASE_URL")?),
        ("IDENTITY_SERVICE_URL", "http://127.0.0.1:4100".to_owned()),
        ("PROVISIONING_SERVICE_TOKEN", "prov-tok".repeat(4)),
        ("S3_ENDPOINT", "http://127.0.0.1:9000".to_owned()),
        ("S3_BUCKET", "portal-bucket".to_owned()),
        ("S3_ACCESS_KEY_ID", "ak-test".to_owned()),
        ("S3_SECRET_ACCESS_KEY", "sk-test".to_owned()),
    ]);
    let cfg = PortalConfig::from_env_with(|key| env.get(key).cloned())?;
    let mut state = PortalState::from_config(cfg).await?;
    state.school_snapshot = Arc::new(SchoolAt(place));
    Ok(build_router(state))
}

async fn get_calendar(app: Router) -> Result<(StatusCode, Option<String>, Value), TestError> {
    get_answer(app, "/portal/public/prayer-calendar").await
}

async fn get_month(
    app: &Router,
    month: &str,
) -> Result<(StatusCode, Option<String>, Value), TestError> {
    let uri = format!("/portal/public/prayer-calendar/{month}");
    get_answer(app.clone(), &uri).await
}

async fn get_answer(
    app: Router,
    uri: &str,
) -> Result<(StatusCode, Option<String>, Value), TestError> {
    let request = Request::get(uri).body(Body::empty())?;
    let answer = app.oneshot(request).await?;
    let status = answer.status();
    let cache = answer
        .headers()
        .get(CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let body = to_bytes(answer.into_body(), 64 * 1024).await?;
    Ok((status, cache, serde_json::from_slice(&body)?))
}

#[tokio::test]
async fn answers_with_the_hijri_months_and_two_days_of_prayer() -> Result<(), TestError> {
    let app = portal_at(Some((-7.2, 107.9))).await?;
    let (status, cache, body) = get_calendar(app.clone()).await?;
    let today = today_jakarta(&jakarta_tz());
    let days = &body["data"]["prayer"]["days"];

    assert_eq!(status, StatusCode::OK);
    assert_eq!(cache.as_deref(), Some("public, max-age=60"));
    assert_eq!(
        body["data"]["hijriMonths"].as_array().map(Vec::len),
        Some(25)
    );
    assert_eq!(days[0]["date"], today.to_string());
    assert_eq!(days[1]["date"], today.tomorrow()?.to_string());
    assert_eq!(days[2], Value::Null);
    for name in ["fajr", "sunrise", "dhuhr", "asr", "maghrib", "isha"] {
        let time = days[0][name].as_str().unwrap_or_default();
        assert!(time.len() == 5 && time.contains(':'), "{name}: {time}");
    }
    assert_eq!(get_calendar(app).await?.2, body);
    Ok(())
}

#[tokio::test]
async fn keeps_the_hijri_months_without_a_school_location() -> Result<(), TestError> {
    let (status, _, body) = get_calendar(portal_at(None).await?).await?;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["prayer"], Value::Null);
    assert_eq!(
        body["data"]["hijriMonths"].as_array().map(Vec::len),
        Some(25)
    );
    Ok(())
}

#[tokio::test]
async fn refuses_instead_of_giving_a_wrong_time() -> Result<(), TestError> {
    let (status, cache, body) = get_calendar(portal_at(Some((97.0, 107.9))).await?).await?;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(cache, None);
    assert_eq!(body["code"], "PRAYER_CALENDAR_UNAVAILABLE");
    assert_eq!(body["data"], Value::Null);
    Ok(())
}

#[tokio::test]
async fn answers_with_every_day_of_the_twelve_months() -> Result<(), TestError> {
    let app = portal_at(Some((-7.2, 107.9))).await?;
    let today = today_jakarta(&jakarta_tz());
    let (_, _, calendar) = get_calendar(app.clone()).await?;
    let mut listed = Vec::new();
    for ahead in 0..12 {
        let first = today.first_of_month().checked_add(ahead.months())?;
        let (status, cache, body) = get_month(&app, &first.strftime("%Y/%m").to_string()).await?;
        let days = body["data"]["days"].as_array().ok_or("missing days")?;

        assert_eq!(status, StatusCode::OK, "{first}");
        assert_eq!(cache.as_deref(), Some("public, max-age=60"));
        assert_eq!(body["data"]["month"], first.strftime("%Y-%m").to_string());
        assert_eq!(days.len(), usize::try_from(first.days_in_month())?);
        assert_eq!(days[0]["date"], first.to_string());
        listed.extend(days.clone());
    }
    for day in calendar["data"]["prayer"]["days"]
        .as_array()
        .ok_or("missing days")?
    {
        assert!(listed.contains(day), "{day}");
    }
    Ok(())
}

#[tokio::test]
async fn refuses_a_month_outside_the_twelve_and_text() -> Result<(), TestError> {
    let app = portal_at(None).await?;
    let first = today_jakarta(&jakarta_tz()).first_of_month();
    let before = first.checked_sub(1.month())?.strftime("%Y/%m").to_string();
    let after = first
        .checked_add(12.months())?
        .strftime("%Y/%m")
        .to_string();
    let no_month = format!("{}/13", first.year());

    for month in [
        &before, &after, &no_month, "2027/0", "2027/abc", "abc/1", "99999/1", "2027/999",
    ] {
        let (status, cache, body) = get_month(&app, month).await?;
        assert_eq!(status, StatusCode::NOT_FOUND, "{month}");
        assert_eq!(cache, None);
        assert_eq!(body["code"], "PRAYER_MONTH_NOT_FOUND", "{month}");
    }
    Ok(())
}

#[tokio::test]
async fn refuses_a_month_without_a_school_location() -> Result<(), TestError> {
    let month = today_jakarta(&jakarta_tz()).strftime("%Y/%m").to_string();
    for place in [None, Some((97.0, 107.9))] {
        let (status, cache, body) = get_month(&portal_at(place).await?, &month).await?;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(cache, None);
        assert_eq!(body["code"], "PRAYER_CALENDAR_UNAVAILABLE");
    }
    Ok(())
}
