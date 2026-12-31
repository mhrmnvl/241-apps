use std::error::Error;

use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::school_profile_lists::{
    Answer, public_editorial, publish, save, valid_editorial_payload,
};
use super::{TestResult, build_harness, send_json};

pub(super) async fn profile_uri(app: &Router, action: &str) -> Result<String, Box<dyn Error>> {
    let uri = "/portal/school-profile";
    let (status, _, body) = send_json(app, Method::GET, uri, Some("tok-portal"), None).await?;
    assert_eq!(status, StatusCode::OK);
    let seen: Vec<String> = ["draftUpdatedAt", "publishedAt"]
        .into_iter()
        .filter_map(|key| Some(format!("{key}={}", body["data"][key].as_str()?)))
        .collect();
    Ok(format!("{uri}/{action}?{}", seen.join("&")))
}

fn titled(headline: &str) -> Value {
    let mut payload = valid_editorial_payload(None, None);
    payload["hero"]["headline"] = json!(headline);
    payload
}

async fn save_at(app: &Router, uri: &str, headline: &str) -> Answer {
    let payload = Some(titled(headline));
    let (status, _, body) = send_json(app, Method::PUT, uri, Some("tok-portal"), payload).await?;
    Ok((status, body))
}

async fn post_at(app: &Router, uri: &str) -> Answer {
    let (status, _, body) = send_json(app, Method::POST, uri, Some("tok-portal"), None).await?;
    Ok((status, body))
}

async fn stored_draft(app: &Router) -> Result<Value, Box<dyn Error>> {
    let uri = "/portal/school-profile";
    let (_, _, mut body) = send_json(app, Method::GET, uri, Some("tok-portal"), None).await?;
    Ok(body["data"]["draft"]["hero"]["headline"].take())
}

fn assert_refused(answer: &(StatusCode, Value)) {
    assert_eq!(answer.0, StatusCode::CONFLICT);
    assert_eq!(answer.1["code"], "PROFILE_CHANGED");
}

#[sqlx::test(migrations = "./migrations")]
async fn of_two_saves_at_the_same_time_one_is_refused(pool: PgPool) -> TestResult {
    let h = build_harness(pool)?;
    for _ in 0..5 {
        let uri = profile_uri(&h.app, "draft").await?;
        let (first, second) = tokio::join!(
            save_at(&h.app, &uri, "First"),
            save_at(&h.app, &uri, "Second")
        );
        let (first, second) = (first?, second?);
        let (winner, loser) = if first.0 == StatusCode::OK {
            ("First", second)
        } else {
            assert_eq!(second.0, StatusCode::OK);
            ("Second", first)
        };
        assert_refused(&loser);
        assert_eq!(stored_draft(&h.app).await?, winner);
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn nobody_publishes_or_discards_a_draft_they_have_not_seen(pool: PgPool) -> TestResult {
    let h = build_harness(pool)?;
    save(&h.app, titled("Seen")).await?;
    let old_publish = profile_uri(&h.app, "publish").await?;
    let old_discard = profile_uri(&h.app, "discard").await?;
    save(&h.app, titled("Unseen")).await?;

    assert_refused(&post_at(&h.app, &old_publish).await?);
    assert_refused(&post_at(&h.app, &old_discard).await?);
    assert_refused(&post_at(&h.app, "/portal/school-profile/publish").await?);
    assert_eq!(stored_draft(&h.app).await?, "Unseen");

    assert_eq!(publish(&h.app).await?.0, StatusCode::OK);
    let shown = public_editorial(&h.app).await?;
    assert_eq!(shown["hero"]["headline"], "Unseen");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_page_from_before_a_publish_cannot_save(pool: PgPool) -> TestResult {
    let h = build_harness(pool)?;
    let before_everything = profile_uri(&h.app, "draft").await?;
    save(&h.app, titled("Published")).await?;
    let before_publish = profile_uri(&h.app, "draft").await?;
    publish(&h.app).await?;

    for uri in [&before_everything, &before_publish] {
        assert_refused(&save_at(&h.app, uri, "Old page").await?);
    }
    assert_eq!(stored_draft(&h.app).await?, Value::Null);

    let current = profile_uri(&h.app, "draft").await?;
    let (status, _) = save_at(&h.app, &current, "New page").await?;
    assert_eq!(status, StatusCode::OK);
    Ok(())
}
