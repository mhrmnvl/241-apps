mod payments_savings_me {
    pub mod fakes;
    pub mod helpers;
}

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use finance_service::modules::payments::{
    CreatePaymentInTxInput, PaymentAllocationInput, create_payment_in_tx,
    get_payer_payment_summary, list_payments_for_payer,
};
use finance_service::modules::savings::sum_total_liability;
use finance_service::shared::enums::PaymentMethod;
use finance_service::shared::proof_upload::MAX_PROOF_BYTES;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use payments_savings_me::fakes::*;
use payments_savings_me::helpers::*;

#[sqlx::test(migrations = "./migrations")]
async fn payment_multi_bill_allocation_list_and_journal_posting(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let ldks_id = fetch_fee_type_id(&pool, "LDKS").await?;
    let (b1, i1) = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        None,
        Some((2026, 12)),
    )
    .await?;
    let (b2, i2) = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        ldks_id,
        250_000,
        "2026-12-01",
        None,
        None,
    )
    .await?;

    let (status, created) = send_json(
        &ctx.app,
        Method::POST,
        "/finance-payments",
        Some("staff"),
        Some(json!({
            "payerUserId": ctx.student_a,
            "paymentDate": "2026-12-04",
            "cashAccountId": cash_id,
            "paymentMethod": "CASH",
            "allocations": [
                { "billId": b1, "billItemId": i1, "amount": 150_000 },
                { "billId": b2, "billItemId": i2, "amount": 100_000 }
            ],
            "note": "Bayar SPP + cicil LDKS"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED, "create payment: {created}");
    assert!(
        created["data"]["receiptNumber"]
            .as_str()
            .unwrap_or("")
            .starts_with("KWT-202612-")
    );
    assert_eq!(created["data"]["totalAmount"], 250_000);
    let payment_id: Uuid = created["data"]["id"].as_str().ok_or("id")?.parse()?;

    let (list_st, list_body) = send_json(
        &ctx.app,
        Method::GET,
        &format!(
            "/finance-payments?payerUserId={}&status=POSTED",
            ctx.student_a
        ),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 1);
    assert!(list_body["meta"].get("totalPages").is_none());

    let (get_st, _) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-payments/{payment_id}"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(get_st, StatusCode::OK);
    let (_, bill1) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-bills/{b1}"),
        Some("staff"),
        None,
    )
    .await?;
    let (_, bill2) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-bills/{b2}"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(bill1["data"]["status"], "PAID");
    assert_eq!(bill2["data"]["status"], "PARTIAL");
    assert_eq!(
        get_payer_payment_summary(&pool, ctx.student_a)
            .await?
            .total_posted_amount,
        250_000
    );
    assert_eq!(
        list_payments_for_payer(&pool, ctx.student_a).await?.len(),
        1
    );
    assert!(
        ctx.audit
            .snapshot()?
            .iter()
            .any(|e| e.action == "finance-payments.create")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_rejects_overpayment_duplicate_item_and_wrong_payer(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let (b1, i1) = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        None,
        Some((2026, 12)),
    )
    .await?;

    let (dup_st, _) = send_json(
        &ctx.app,
        Method::POST,
        "/finance-payments",
        Some("staff"),
        Some(json!({
            "payerUserId": ctx.student_a,
            "paymentDate": "2026-12-04",
            "cashAccountId": cash_id,
            "paymentMethod": "CASH",
            "allocations": [
                { "billId": b1, "billItemId": i1, "amount": 50_000 },
                { "billId": b1, "billItemId": i1, "amount": 50_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(dup_st, StatusCode::BAD_REQUEST);

    let (over_st, over_body) = send_json(
        &ctx.app,
        Method::POST,
        "/finance-payments",
        Some("staff"),
        Some(json!({
            "payerUserId": ctx.student_a,
            "paymentDate": "2026-12-04",
            "cashAccountId": cash_id,
            "paymentMethod": "CASH",
            "allocations": [{ "billId": b1, "billItemId": i1, "amount": 200_000 }]
        })),
    )
    .await?;
    assert_eq!(over_st, StatusCode::CONFLICT);
    assert_eq!(over_body["code"], "OVERPAYMENT_NOT_ALLOWED");

    let (wrong_st, _) = send_json(
        &ctx.app,
        Method::POST,
        "/finance-payments",
        Some("staff"),
        Some(json!({
            "payerUserId": ctx.student_b,
            "paymentDate": "2026-12-04",
            "cashAccountId": cash_id,
            "paymentMethod": "CASH",
            "allocations": [{ "billId": b1, "billItemId": i1, "amount": 50_000 }]
        })),
    )
    .await?;
    assert_eq!(wrong_st, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_concurrent_overpayment_race_allows_only_one(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let (b1, i1) = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        None,
        Some((2026, 12)),
    )
    .await?;

    let payload = json!({
        "payerUserId": ctx.student_a,
        "paymentDate": "2026-12-04",
        "cashAccountId": cash_id,
        "paymentMethod": "CASH",
        "allocations": [{ "billId": b1, "billItemId": i1, "amount": 100_000 }]
    });
    let (r1, r2) = tokio::join!(
        send_json(
            &ctx.app,
            Method::POST,
            "/finance-payments",
            Some("staff"),
            Some(payload.clone())
        ),
        send_json(
            &ctx.app,
            Method::POST,
            "/finance-payments",
            Some("staff"),
            Some(payload)
        ),
    );
    let ((s1, b_1), (s2, b_2)) = (r1?, r2?);
    assert_eq!(
        [s1, s2]
            .iter()
            .filter(|&&s| s == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        [s1, s2]
            .iter()
            .filter(|&&s| s == StatusCode::CONFLICT)
            .count(),
        1
    );
    let conflict_body = if s1 == StatusCode::CONFLICT { b_1 } else { b_2 };
    assert_eq!(conflict_body["code"], "OVERPAYMENT_NOT_ALLOWED");

    let (_, bill) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-bills/{b1}"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(bill["data"]["paidAmount"], 100_000);
    assert_eq!(bill["data"]["status"], "PARTIAL");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_void_restores_bill_and_blocks_locked_cashier_deposit(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let (b1, i1) = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        None,
        Some((2026, 12)),
    )
    .await?;
    let p1 = post_single_payment(
        &ctx.app,
        ctx.student_a,
        cash_id,
        "2026-12-04",
        b1,
        i1,
        150_000,
    )
    .await?;

    insert_cashier_deposit(
        &pool,
        "BILL_PAYMENT",
        "payment_id",
        p1,
        150_000,
        "DRAFT",
        ctx.actor_id,
    )
    .await?;
    let (void_st, void_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/{p1}/void"),
        Some("staff"),
        Some(json!({ "voidReason": "Salah kasir" })),
    )
    .await?;
    assert_eq!(void_st, StatusCode::OK, "void draft deposit: {void_body}");
    assert_eq!(void_body["data"]["status"], "VOIDED");
    assert_voided_by(&void_body["data"], ctx.actor_id);

    let (revoid_st, revoid_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/{p1}/void"),
        Some("staff"),
        Some(json!({ "voidReason": "Ulang" })),
    )
    .await?;
    assert_eq!(revoid_st, StatusCode::CONFLICT);
    assert_eq!(revoid_body["code"], "PAYMENT_ALREADY_VOIDED");

    let (_, restored) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-bills/{b1}"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(restored["data"]["paidAmount"], 0);
    assert_eq!(restored["data"]["status"], "OPEN");

    let p2 = post_single_payment(
        &ctx.app,
        ctx.student_a,
        cash_id,
        "2026-12-05",
        b1,
        i1,
        150_000,
    )
    .await?;
    insert_cashier_deposit(
        &pool,
        "BILL_PAYMENT",
        "payment_id",
        p2,
        150_000,
        "SUBMITTED",
        ctx.actor_id,
    )
    .await?;
    let (blocked_st, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/{p2}/void"),
        Some("staff"),
        Some(json!({ "voidReason": "Harus ditolak" })),
    )
    .await?;
    assert_eq!(blocked_st, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_receipt_enriches_school_and_fails_soft_on_outage(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let (b1, i1) = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        None,
        Some((2026, 12)),
    )
    .await?;
    let payment_id = post_single_payment(
        &ctx.app,
        ctx.student_a,
        cash_id,
        "2026-12-04",
        b1,
        i1,
        50_000,
    )
    .await?;

    let (st, receipt) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-payments/{payment_id}/receipt"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "receipt: {receipt}");
    assert_eq!(receipt["data"]["school"]["name"], "MTs Persis 241 Test");
    assert_eq!(receipt["data"]["totalAmount"], 50_000);
    assert_eq!(receipt["data"]["remainingAmount"], 100_000);

    let fail_ctx = build_ctx(pool, FakeSchoolProfileMode::Failing, false)?;
    let (fail_st, fail_receipt) = send_json(
        &fail_ctx.app,
        Method::GET,
        &format!("/finance-payments/{payment_id}/receipt"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(fail_st, StatusCode::OK);
    assert_eq!(
        fail_receipt["data"]["school"]["name"],
        "MTs Persis 241 Al-Ikhlash"
    );
    Ok(())
}

async fn assert_pdf_download_headers(app: &axum::Router, uri: &str) -> TestResult {
    let req = Request::builder()
        .method(Method::GET)
        .uri(uri)
        .header(header::AUTHORIZATION, "Bearer staff")
        .body(Body::empty())?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let h = resp.headers();
    assert_eq!(
        h.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()),
        Some("application/pdf")
    );
    assert_eq!(
        h.get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        h.get(header::CACHE_CONTROL).and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    assert!(
        h.get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.starts_with("attachment;"))
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_proof_upload_validation_and_413(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let (b1, i1) = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        None,
        Some((2026, 12)),
    )
    .await?;
    let payment_id = post_single_payment(
        &ctx.app,
        ctx.student_a,
        cash_id,
        "2026-12-04",
        b1,
        i1,
        150_000,
    )
    .await?;
    let proof_uri = format!("/finance-payments/{payment_id}/proof");

    let (bad_st, bad_body) =
        send_multipart_proof(&ctx.app, &proof_uri, "staff", "bad.webp", b"RIFF1234WEBP").await?;
    assert_eq!(bad_st, StatusCode::BAD_REQUEST);
    assert_eq!(bad_body["code"], "INVALID_FILE_TYPE");

    let mut oversized = b"%PDF-1.7\n".to_vec();
    oversized.resize(MAX_PROOF_BYTES + 1, b'A');
    let (big_st, _) =
        send_multipart_proof(&ctx.app, &proof_uri, "staff", "huge.pdf", &oversized).await?;
    assert_eq!(big_st, StatusCode::PAYLOAD_TOO_LARGE);

    let (up_st, _) = send_multipart_proof(
        &ctx.app,
        &proof_uri,
        "staff",
        "kwitansi.pdf",
        b"%PDF-1.7\nok",
    )
    .await?;
    assert_eq!(up_st, StatusCode::OK);
    assert_pdf_download_headers(&ctx.app, &proof_uri).await
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_proof_refcount_safe_replace_and_orphan_cleanup(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let (b1, i1) = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        None,
        Some((2026, 12)),
    )
    .await?;
    let payment_id = post_single_payment(
        &ctx.app,
        ctx.student_a,
        cash_id,
        "2026-12-04",
        b1,
        i1,
        150_000,
    )
    .await?;
    let proof_uri = format!("/finance-payments/{payment_id}/proof");

    let (_, up1) =
        send_multipart_proof(&ctx.app, &proof_uri, "staff", "k1.pdf", b"%PDF-1.7\nok").await?;
    let first_id: Uuid = up1["data"]["proofFile"]["id"]
        .as_str()
        .ok_or("id")?
        .parse()?;
    let first_key = up1["data"]["proofFile"]["storageKey"]
        .as_str()
        .ok_or("key")?
        .to_owned();

    sqlx::query(
        "INSERT INTO transfer_confirmations \
         (id, confirmation_number, payer_user_id, target_cash_account_id, transfer_date, amount, proof_file_id, status) \
         VALUES ($1, 'TRF-202612-0001', $2, $3, '2026-12-04', 150000, $4, 'APPROVED')",
    )
    .bind(Uuid::new_v4())
    .bind(ctx.student_a)
    .bind(cash_id)
    .bind(first_id)
    .execute(&pool)
    .await?;

    let (st2, up2) = send_multipart_proof(
        &ctx.app,
        &proof_uri,
        "staff",
        "k2.png",
        &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A],
    )
    .await?;
    assert_eq!(st2, StatusCode::OK);
    assert!(!ctx.storage.deleted()?.contains(&first_key));
    let second_key = up2["data"]["proofFile"]["storageKey"]
        .as_str()
        .ok_or("key2")?
        .to_owned();

    let (st3, _) = send_multipart_proof(
        &ctx.app,
        &proof_uri,
        "staff",
        "k3.jpg",
        &[0xFF, 0xD8, 0xFF, 0xE0],
    )
    .await?;
    assert_eq!(st3, StatusCode::OK);
    assert!(ctx.storage.deleted()?.contains(&second_key));

    ctx.storage.arm_void_on_next_put(pool.clone(), payment_id)?;
    let (race_st, race_body) = send_multipart_proof(
        &ctx.app,
        &proof_uri,
        "staff",
        "orphan.pdf",
        b"%PDF-1.7\norphan",
    )
    .await?;
    assert_eq!(race_st, StatusCode::CONFLICT);
    assert_eq!(race_body["code"], "PAYMENT_ALREADY_VOIDED");
    assert_eq!(ctx.storage.keys()?.len(), 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_create_in_tx_reuses_existing_proof_file_id(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let (b1, i1) = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        None,
        Some((2026, 12)),
    )
    .await?;
    let proof_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO finance_proof_files (id, original_name, mime_type, size_bytes, storage_key, uploaded_by_id) \
         VALUES ($1, 'trf.jpg', 'image/jpeg', 12, $2, $3)",
    )
    .bind(proof_id)
    .bind(format!("finance/proofs/{proof_id}"))
    .bind(ctx.student_a)
    .execute(&pool)
    .await?;

    let mut tx = pool.begin().await?;
    let payment = create_payment_in_tx(
        &mut tx,
        CreatePaymentInTxInput {
            payer_user_id: ctx.student_a,
            payment_date: jiff::civil::date(2026, 12, 4),
            cash_account_id: cash_id,
            payment_method: PaymentMethod::Transfer,
            allocations: vec![PaymentAllocationInput {
                bill_id: b1,
                bill_item_id: i1,
                amount: 150_000,
            }],
            proof_file_id: Some(proof_id),
            note: Some("Konfirmasi transfer".to_owned()),
            actor_id: ctx.actor_id,
        },
    )
    .await?;
    tx.commit().await?;
    assert_eq!(payment.proof_file_id, Some(proof_id));
    assert_eq!(payment.total_amount, 150_000);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn savings_deposit_opening_backdated_list_and_fail_soft_enrichment(
    pool: PgPool,
) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;

    let (st1, tx1) = post_savings_tx(
        &ctx.app,
        "/finance-savings/deposit",
        ctx.student_a,
        cash_id,
        "2026-12-05",
        100_000,
        false,
    )
    .await?;
    assert_eq!(st1, StatusCode::CREATED, "deposit: {tx1}");
    assert_eq!(tx1["data"]["type"], "DEPOSIT");

    let (st2, tx2) = post_savings_tx(
        &ctx.app,
        "/finance-savings/deposit",
        ctx.student_a,
        cash_id,
        "2026-12-01",
        50_000,
        true,
    )
    .await?;
    assert_eq!(st2, StatusCode::CREATED, "opening: {tx2}");
    assert_eq!(tx2["data"]["type"], "OPENING_BALANCE");
    assert_eq!(tx2["data"]["balanceAfter"], 50_000);

    let j2_id: Uuid = tx2["data"]["journalEntryId"]
        .as_str()
        .ok_or("jid")?
        .parse()?;
    let j2_source: String =
        sqlx::query_scalar("SELECT source_type FROM journal_entries WHERE id = $1")
            .bind(j2_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(j2_source, "OPENING_BALANCE");

    let (list_st, list_body) = send_json(
        &ctx.app,
        Method::GET,
        &format!(
            "/finance-savings/{}/transactions?sortOrder=asc",
            ctx.student_a
        ),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(list_body["meta"]["currentBalance"], 150_000);
    assert_eq!(list_body["data"][0]["balanceAfter"], 50_000);
    assert_eq!(list_body["data"][1]["balanceAfter"], 150_000);
    assert!(list_body["meta"].get("totalPages").is_none());

    let (acc_st, acc_body) = send_json(
        &ctx.app,
        Method::GET,
        "/finance-savings",
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(acc_st, StatusCode::OK);
    assert_eq!(acc_body["meta"]["totalSavingsLiability"], 150_000);
    assert_eq!(acc_body["data"][0]["studentName"], "Ahmad Fauzi");
    assert_eq!(sum_total_liability(&pool).await?, 150_000);

    let fail_ctx = build_ctx(pool, default_school(), true)?;
    let (fs_st, fs_body) = send_json(
        &fail_ctx.app,
        Method::GET,
        "/finance-savings",
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(fs_st, StatusCode::OK);
    assert!(fs_body["data"][0]["studentName"].is_null());

    let (empty_tx_st, empty_tx_body) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-savings/{}/transactions", ctx.student_c),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(empty_tx_st, StatusCode::OK);
    assert!(empty_tx_body["meta"]["accountId"].is_null());
    assert_eq!(empty_tx_body["meta"]["currentBalance"], 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn savings_withdraw_and_concurrent_race_allow_only_one(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;
    let (dep_st, _) = post_savings_tx(
        &ctx.app,
        "/finance-savings/deposit",
        ctx.student_a,
        cash_id,
        "2026-12-01",
        100_000,
        false,
    )
    .await?;
    assert_eq!(dep_st, StatusCode::CREATED);

    let (over_st, over_body) = post_savings_tx(
        &ctx.app,
        "/finance-savings/withdraw",
        ctx.student_a,
        cash_id,
        "2026-12-02",
        150_000,
        false,
    )
    .await?;
    assert_eq!(over_st, StatusCode::CONFLICT);
    assert_eq!(over_body["code"], "INSUFFICIENT_SAVINGS_BALANCE");

    let (r1, r2) = tokio::join!(
        post_savings_tx(
            &ctx.app,
            "/finance-savings/withdraw",
            ctx.student_a,
            cash_id,
            "2026-12-02",
            70_000,
            false
        ),
        post_savings_tx(
            &ctx.app,
            "/finance-savings/withdraw",
            ctx.student_a,
            cash_id,
            "2026-12-02",
            70_000,
            false
        ),
    );
    let ((s1, b1), (s2, b2)) = (r1?, r2?);
    assert_eq!(
        [s1, s2]
            .iter()
            .filter(|&&s| s == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        [s1, s2]
            .iter()
            .filter(|&&s| s == StatusCode::CONFLICT)
            .count(),
        1
    );
    let conflict = if s1 == StatusCode::CONFLICT { b1 } else { b2 };
    assert_eq!(conflict["code"], "INSUFFICIENT_SAVINGS_BALANCE");
    assert_eq!(sum_total_liability(&pool).await?, 30_000);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn savings_void_recomputes_running_balances_and_blocks_negative_or_locked(
    pool: PgPool,
) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let cash_id = fetch_seeded_cash_account_id(&pool).await?;

    let (_, d1) = post_savings_tx(
        &ctx.app,
        "/finance-savings/deposit",
        ctx.student_a,
        cash_id,
        "2026-12-01",
        100_000,
        false,
    )
    .await?;
    let (_, w1) = post_savings_tx(
        &ctx.app,
        "/finance-savings/withdraw",
        ctx.student_a,
        cash_id,
        "2026-12-02",
        80_000,
        false,
    )
    .await?;
    let (_, d2) = post_savings_tx(
        &ctx.app,
        "/finance-savings/deposit",
        ctx.student_a,
        cash_id,
        "2026-12-03",
        100_000,
        false,
    )
    .await?;
    let d1_id: Uuid = d1["data"]["id"].as_str().ok_or("d1")?.parse()?;
    let w1_id: Uuid = w1["data"]["id"].as_str().ok_or("w1")?.parse()?;
    let d2_id: Uuid = d2["data"]["id"].as_str().ok_or("d2")?.parse()?;

    let (neg_st, neg_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-savings/transactions/{d1_id}/void"),
        Some("staff"),
        Some(json!({ "voidReason": "Out of order void" })),
    )
    .await?;
    assert_eq!(
        neg_st,
        StatusCode::CONFLICT,
        "intermediate negative: {neg_body}"
    );
    assert_eq!(neg_body["code"], "SAVINGS_VOID_BREAKS_HISTORY");
    assert_eq!(sum_total_liability(&pool).await?, 120_000);

    insert_cashier_deposit(
        &pool,
        "SAVINGS_DEPOSIT",
        "savings_transaction_id",
        d2_id,
        100_000,
        "RECEIVED",
        ctx.actor_id,
    )
    .await?;
    let (lock_st, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-savings/transactions/{d2_id}/void"),
        Some("staff"),
        Some(json!({ "voidReason": "Locked deposit" })),
    )
    .await?;
    assert_eq!(lock_st, StatusCode::CONFLICT);

    let (ok_st, ok_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-savings/transactions/{w1_id}/void"),
        Some("staff"),
        Some(json!({ "voidReason": "Batal tarik" })),
    )
    .await?;
    assert_eq!(ok_st, StatusCode::OK, "void withdraw: {ok_body}");
    assert_voided_by(&ok_body["data"], ctx.actor_id);
    assert_eq!(sum_total_liability(&pool).await?, 200_000);

    let (again_st, again_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-savings/transactions/{w1_id}/void"),
        Some("staff"),
        Some(json!({ "voidReason": "Double void" })),
    )
    .await?;
    assert_eq!(again_st, StatusCode::CONFLICT);
    assert_eq!(again_body["code"], "SAVINGS_TX_ALREADY_VOIDED");
    Ok(())
}

async fn seed_me_finance_bills(
    ctx: &TestCtx,
    pool: &PgPool,
) -> Result<(Uuid, Uuid, Uuid, Uuid), Box<dyn std::error::Error>> {
    let spp_id = fetch_fee_type_id(pool, "SPP_BULANAN").await?;
    let ldks_id = fetch_fee_type_id(pool, "LDKS").await?;
    let (ba1, ia1) = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        spp_id,
        150_000,
        "2026-01-01",
        Some("2026-01-10"),
        Some((2026, 1)),
    )
    .await?;
    let _ = issue_student_bill(
        &ctx.app,
        ctx.student_a,
        ldks_id,
        250_000,
        "2026-12-01",
        Some("2099-12-31"),
        None,
    )
    .await?;
    let (bb1, ib1) = issue_student_bill(
        &ctx.app,
        ctx.student_b,
        spp_id,
        150_000,
        "2026-12-01",
        None,
        Some((2026, 12)),
    )
    .await?;
    Ok((ba1, ia1, bb1, ib1))
}

async fn seed_me_finance_fixture(
    ctx: &TestCtx,
    pool: &PgPool,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let cash_id = fetch_seeded_cash_account_id(pool).await?;
    let (ba1, ia1, bb1, ib1) = seed_me_finance_bills(ctx, pool).await?;
    let pa = post_single_payment(
        &ctx.app,
        ctx.student_a,
        cash_id,
        "2026-12-04",
        ba1,
        ia1,
        50_000,
    )
    .await?;
    let pb = post_single_payment(
        &ctx.app,
        ctx.student_b,
        cash_id,
        "2026-12-04",
        bb1,
        ib1,
        150_000,
    )
    .await?;
    let (dep_st, _) = post_savings_tx(
        &ctx.app,
        "/finance-savings/deposit",
        ctx.student_a,
        cash_id,
        "2026-12-04",
        75_000,
        false,
    )
    .await?;
    assert_eq!(dep_st, StatusCode::CREATED);
    Ok((pa, pb))
}

#[sqlx::test(migrations = "./migrations")]
async fn me_finance_scopes_strictly_to_user_and_prevents_idor(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school(), false)?;
    let (pa, pb) = seed_me_finance_fixture(&ctx, &pool).await?;

    let (sum_st, sum) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/summary",
        Some("student-a"),
        None,
    )
    .await?;
    assert_eq!(sum_st, StatusCode::OK, "summary: {sum}");
    assert_eq!(sum["data"]["overdueAmount"], 100_000);
    assert_eq!(sum["data"]["runningInstallmentRemaining"], 250_000);
    assert_eq!(sum["data"]["totalRemaining"], 350_000);
    assert_eq!(sum["data"]["unpaidBillCount"], 2);
    assert_eq!(sum["data"]["totalPaidAmount"], 50_000);
    assert_eq!(sum["data"]["savingsBalance"], 75_000);

    let (_, bills) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/bills",
        Some("student-a"),
        None,
    )
    .await?;
    assert_eq!(bills["meta"]["total"], 2);
    let (_, pays) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/payments",
        Some("student-a"),
        None,
    )
    .await?;
    assert_eq!(pays["meta"]["total"], 1);
    assert_eq!(pays["data"][0]["id"], pa.to_string());
    assert_eq!(pays["data"][0]["receivedByName"], Value::Null);
    assert_eq!(bills["data"][0]["createdByName"], Value::Null);

    let (own_st, _) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/me/finance/payments/{pa}/receipt"),
        Some("student-a"),
        None,
    )
    .await?;
    assert_eq!(own_st, StatusCode::OK);
    let (idor_st, _) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/me/finance/payments/{pb}/receipt"),
        Some("student-a"),
        None,
    )
    .await?;
    assert_eq!(idor_st, StatusCode::NOT_FOUND);

    let (sav_st, sav) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/savings",
        Some("student-a"),
        None,
    )
    .await?;
    assert_eq!(sav_st, StatusCode::OK);
    assert_eq!(sav["meta"]["currentBalance"], 75_000);

    let (empty_st, empty_sav) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/savings",
        Some("student-c"),
        None,
    )
    .await?;
    assert_eq!(empty_st, StatusCode::OK);
    assert!(empty_sav["meta"]["accountId"].is_null());

    let (f1, _) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/savings",
        Some("student-a-bills-only"),
        None,
    )
    .await?;
    assert_eq!(f1, StatusCode::FORBIDDEN);
    let (f2, _) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/bills",
        Some("student-a-savings-only"),
        None,
    )
    .await?;
    assert_eq!(f2, StatusCode::FORBIDDEN);
    Ok(())
}
