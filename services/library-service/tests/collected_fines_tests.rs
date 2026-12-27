use jiff::civil::date;
use library_service::modules::circulation::collected_fines;
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn seed_fine(
    pool: &PgPool,
    amount: i64,
    status: &str,
    paid_at: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "WITH title AS (
           INSERT INTO book_titles (category_id, title, author)
           SELECT id, 'Buku', 'Penulis' FROM book_categories LIMIT 1
           RETURNING id
         ), copy AS (
           INSERT INTO book_copies (title_id, copy_code, status, condition, acquisition_source)
           SELECT id, gen_random_uuid()::text, 'AVAILABLE', 'GOOD', 'PURCHASE' FROM title
           RETURNING id
         ), loan AS (
           INSERT INTO book_loans (copy_id, borrower_user_id, borrower_type, status, borrowed_at, due_date, issued_by_id)
           SELECT id, $1, 'STUDENT', 'RETURNED', now(), current_date, $1 FROM copy
           RETURNING id
         )
         INSERT INTO loan_fines (loan_id, borrower_user_id, reason, amount_rupiah, status, paid_at)
         SELECT id, $1, 'OVERDUE', $2, $3, $4::timestamptz FROM loan",
    )
    .bind(Uuid::new_v4())
    .bind(amount)
    .bind(status)
    .bind(paid_at)
    .execute(pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_sum_counts_paid_fines_of_the_school_days_in_the_range(pool: PgPool) -> TestResult {
    seed_fine(&pool, 1_000, "PAID", Some("2026-11-30T16:59:59Z")).await?;
    seed_fine(&pool, 2_000, "PAID", Some("2026-11-30T17:00:00Z")).await?;
    seed_fine(&pool, 4_000, "PAID", Some("2026-12-31T16:59:59Z")).await?;
    seed_fine(&pool, 8_000, "PAID", Some("2026-12-31T17:00:00Z")).await?;
    seed_fine(&pool, 16_000, "UNPAID", None).await?;
    seed_fine(&pool, 32_000, "WAIVED", None).await?;

    let december =
        collected_fines(&pool, &jakarta_tz(), date(2026, 12, 1), date(2026, 12, 31)).await?;
    assert_eq!(december.fine_count, 2);
    assert_eq!(december.total_rupiah, 6_000);

    let nothing = collected_fines(&pool, &jakarta_tz(), date(2026, 1, 1), date(2026, 1, 1)).await?;
    assert_eq!((nothing.fine_count, nothing.total_rupiah), (0, 0));

    let reversed =
        collected_fines(&pool, &jakarta_tz(), date(2026, 12, 2), date(2026, 12, 1)).await;
    assert!(reversed.is_err());
    Ok(())
}
