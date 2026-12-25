mod payments_savings_me {
    pub(crate) mod fakes;
    pub(crate) mod helpers;
}

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use payments_savings_me::fakes::*;
use payments_savings_me::helpers::*;

#[sqlx::test(migrations = "./migrations")]
async fn payments_and_bills_search_and_grade_cover_every_page(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    for (student, day) in [
        (ctx.student_a, "2026-12-01"),
        (ctx.student_b, "2026-12-02"),
        (ctx.student_c, "2026-12-03"),
    ] {
        let (bill, item) = issue_student_bill(
            &ctx.app,
            student,
            spp_id,
            100_000,
            "2026-12-01",
            None,
            Some((2026, 12)),
        )
        .await?;
        post_single_payment(&ctx.app, student, cash_id, day, bill, item, 100_000).await?;
    }

    let read = async |uri: String| -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        send_json(&ctx.app, Method::GET, &uri, Some("staff"), None).await
    };
    for list in ["/finance-payments", "/finance-bills"] {
        for filter in [
            "search=ahmad".to_owned(),
            "search=241001".to_owned(),
            format!("gradeId={}", ctx.grade_a),
        ] {
            let (status, body) = read(format!("{list}?limit=1&{filter}")).await?;
            assert_eq!(status, StatusCode::OK, "{list} {filter}: {body}");
            assert_eq!(body["meta"]["total"], 1, "{list} {filter}");
            assert_eq!(
                body["data"][0]["payerUserId"],
                json!(ctx.student_a),
                "{list} {filter}"
            );
        }
        let (_, empty) = read(format!("{list}?gradeId={}", Uuid::new_v4())).await?;
        assert_eq!(empty["meta"]["total"], 0, "{list} grade without students");
        let (_, both) = read(format!("{list}?search=siti&gradeId={}", ctx.grade_a)).await?;
        assert_eq!(both["meta"]["total"], 0, "{list} search outside the grade");
        let (status, body) = read(format!("{list}?search={}", "a".repeat(101))).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{list}");
        assert_eq!(body["code"], "SEARCH_TOO_LONG", "{list}");
        let (status, _) = read(format!("{list}?gradeId=vii")).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{list}");
    }
    let (_, receipt) = read("/finance-payments?search=KWT-202612-&limit=1".to_owned()).await?;
    assert_eq!(receipt["meta"]["total"], 3);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn grade_filter_refuses_when_students_cannot_be_read(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool, default_school(), true)?;
    for list in ["/finance-payments", "/finance-bills"] {
        let (status, _) = send_json(
            &ctx.app,
            Method::GET,
            &format!("{list}?gradeId={}", ctx.grade_a),
            Some("staff"),
            None,
        )
        .await?;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{list}");
    }
    Ok(())
}
