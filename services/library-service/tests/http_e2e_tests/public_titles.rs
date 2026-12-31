use axum::http::{Method, StatusCode};
use library_service::modules::catalog::domain::{CopyStatus, TitleSortBy};
use library_service::modules::catalog::{
    ListTitlesFilter, UpdateCopyInput, create_copy, delete_copy, delete_title, find_copy_by_code,
    list_titles, update_copy,
};
use serde_json::{Value, json};
use service_kit::pagination::{NormalizedPagination, SortOrder};
use sqlx::PgPool;
use wiremock::MockServer;

use super::{
    AcquisitionSource, CopyCondition, CreateCopyInput, TestResult, make_app, seed_copy, send_json,
};

const TITLES: &str = "/library/public-titles";

async fn shelf(pool: PgPool) -> Result<Value, Box<dyn std::error::Error>> {
    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    let (status, body) = send_json(&app, Method::GET, TITLES, None, Some("prov-123"), None).await?;
    assert_eq!(status, StatusCode::OK);
    Ok(body["data"].clone())
}

async fn set_status(pool: &PgPool, code: &str, status: CopyStatus) -> TestResult {
    let copy = find_copy_by_code(pool, code).await?;
    let change = UpdateCopyInput {
        status: Some(status),
        ..UpdateCopyInput::default()
    };
    update_copy(pool, copy.id, change).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_shelf_tells_title_author_category_and_whether_a_copy_is_free(
    pool: PgPool,
) -> TestResult {
    seed_copy(&pool, "SHELF-1").await?;
    let copy = find_copy_by_code(&pool, "SHELF-1").await?;
    let category: String = sqlx::query_scalar(
        "SELECT c.name FROM book_categories c JOIN book_titles t ON t.category_id = c.id",
    )
    .fetch_one(&pool)
    .await?;
    let expected = |available: bool| {
        json!([{
            "title": "Buku SHELF-1", "author": "Penulis",
            "category": category, "available": available,
        }])
    };
    assert_eq!(shelf(pool.clone()).await?, expected(true));

    set_status(&pool, "SHELF-1", CopyStatus::Maintenance).await?;
    assert_eq!(shelf(pool.clone()).await?, expected(false));

    let second = CreateCopyInput {
        copy_code: "SHELF-2".to_owned(),
        condition: CopyCondition::Good,
        acquisition_source: AcquisitionSource::Bos,
        acquired_at: None,
        notes: Some("Catatan petugas".to_owned()),
    };
    create_copy(&pool, copy.title_id, second).await?;
    assert_eq!(shelf(pool).await?, expected(true));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn titles_without_a_copy_in_the_library_stay_off_the_shelf(pool: PgPool) -> TestResult {
    for code in ["GONE", "RETIRED", "NO-COPY", "KEPT"] {
        seed_copy(&pool, code).await?;
    }
    let gone = find_copy_by_code(&pool, "GONE").await?;
    delete_copy(&pool, gone.id).await?;
    delete_title(&pool, gone.title_id).await?;
    set_status(&pool, "RETIRED", CopyStatus::Retired).await?;
    let copy = find_copy_by_code(&pool, "NO-COPY").await?;
    delete_copy(&pool, copy.id).await?;

    let everything = ListTitlesFilter {
        search: None,
        category_id: None,
        available_only: false,
        sort_by: TitleSortBy::default(),
        sort_order: SortOrder::default(),
    };
    let page = NormalizedPagination {
        page: 1,
        limit: 10,
        offset: 0,
    };
    assert_eq!(list_titles(&pool, &everything, page).await?.total, 3);

    let titles = shelf(pool).await?;
    assert_eq!(titles.as_array().map(Vec::len), Some(1));
    assert_eq!(titles[0]["title"], "Buku KEPT");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_shelf_holds_the_hundred_newest_titles_and_answers_only_other_apps(
    pool: PgPool,
) -> TestResult {
    sqlx::query(
        "WITH added AS (
             INSERT INTO book_titles (category_id, title, author, created_at)
             SELECT (SELECT id FROM book_categories LIMIT 1), 'Buku ' || n, 'Penulis',
                    now() - n * interval '1 day'
             FROM generate_series(1, 101) n
             RETURNING id
         )
         INSERT INTO book_copies (title_id, copy_code, condition, status, acquisition_source)
         SELECT id, id::text, 'GOOD', 'AVAILABLE', 'BOS' FROM added",
    )
    .execute(&pool)
    .await?;
    let titles = shelf(pool.clone()).await?;
    assert_eq!(titles.as_array().map(Vec::len), Some(100));
    assert_eq!(titles[0]["title"], "Buku 1");
    assert_eq!(titles[99]["title"], "Buku 100");

    let mock = MockServer::start().await;
    let app = make_app(pool, &mock.uri())?;
    let (status, _) = send_json(&app, Method::GET, TITLES, None, None, None).await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    Ok(())
}
