use library_service::modules::catalog::domain::{
    AcquisitionSource, CopyCondition, CopyStatus, TitleSortBy,
};
use library_service::modules::catalog::{
    CreateCategoryInput, CreateCopyInput, CreateTitleInput, ListTitlesFilter, UpdateCopyInput,
    UpdateTitleInput, create_category, create_copy, create_title, delete_category, delete_copy,
    delete_title, find_copy_by_code, list_categories, list_copies_by_title, list_titles,
    update_copy, update_title,
};
use library_service::modules::policy::domain::{BorrowerType, UpdatePolicyInput};
use library_service::modules::policy::{get_policy, list_policies, update_policy};
use platform_core::pagination::{NormalizedPagination, SortOrder};
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[sqlx::test(migrations = "./migrations")]
async fn seeded_policies_and_categories_exist_and_policy_validates(pool: PgPool) -> TestResult {
    let policies = list_policies(&pool).await?;
    assert_eq!(policies.len(), 2);

    let student = get_policy(&pool, BorrowerType::Student).await?;
    assert_eq!(student.max_active_loans, 3);
    assert_eq!(student.daily_fine_rupiah, 500);

    let bad = UpdatePolicyInput {
        max_active_loans: 0,
        loan_duration_days: 7,
        max_renewals: 1,
        renewal_duration_days: 7,
        daily_fine_rupiah: 500,
        block_borrow_on_overdue: true,
        block_borrow_on_unpaid_fine: false,
    };
    assert!(
        update_policy(&pool, BorrowerType::Student, bad, Uuid::new_v4())
            .await
            .is_err()
    );

    let ok = UpdatePolicyInput {
        max_active_loans: 4,
        loan_duration_days: 10,
        max_renewals: 2,
        renewal_duration_days: 5,
        daily_fine_rupiah: 1000,
        block_borrow_on_overdue: true,
        block_borrow_on_unpaid_fine: true,
    };
    let updated = update_policy(&pool, BorrowerType::Student, ok, Uuid::new_v4()).await?;
    assert_eq!(updated.max_active_loans, 4);
    assert_eq!(updated.daily_fine_rupiah, 1000);

    let cats = list_categories(&pool).await?;
    assert!(cats.len() >= 10);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn category_and_title_soft_delete_guards_and_isbn_reuse(pool: PgPool) -> TestResult {
    let cat = create_category(
        &pool,
        CreateCategoryInput {
            code: "999".to_owned(),
            name: "Khusus".to_owned(),
        },
    )
    .await?;

    let title = create_title(
        &pool,
        CreateTitleInput {
            category_id: cat.id,
            title: "Tafsir Ringkas".to_owned(),
            author: "Ustadz A".to_owned(),
            publisher: Some("Persis Press".to_owned()),
            publish_year: Some(2024),
            isbn: Some("978-602-0001".to_owned()),
            ddc_code: Some("2X1".to_owned()),
            shelf_location: Some("A-1".to_owned()),
            language: Some("id".to_owned()),
            description: None,
        },
    )
    .await?;

    assert!(delete_category(&pool, cat.id).await.is_err());

    let updated = update_title(
        &pool,
        title.id,
        UpdateTitleInput {
            title: Some("Tafsir Ringkas Edisi 2".to_owned()),
            publish_year: PatchField::Set(2025),
            ..UpdateTitleInput::default()
        },
    )
    .await?;
    assert_eq!(updated.title, "Tafsir Ringkas Edisi 2");
    assert_eq!(updated.publish_year, Some(2025));
    assert_eq!(updated.publisher.as_deref(), Some("Persis Press"));

    delete_title(&pool, title.id).await?;
    delete_category(&pool, cat.id).await?;
    let deleted_cat_err = create_title(
        &pool,
        CreateTitleInput {
            category_id: cat.id,
            title: "Tafsir Kategori Terhapus".to_owned(),
            author: "Ustadz A".to_owned(),
            publisher: None,
            publish_year: Some(2025),
            isbn: None,
            ddc_code: None,
            shelf_location: None,
            language: None,
            description: None,
        },
    )
    .await;
    assert!(deleted_cat_err.is_err());

    let cat2 = create_category(
        &pool,
        CreateCategoryInput {
            code: "998".to_owned(),
            name: "Khusus 2".to_owned(),
        },
    )
    .await?;
    let recreated = create_title(
        &pool,
        CreateTitleInput {
            category_id: cat2.id,
            title: "Tafsir Ulang".to_owned(),
            author: "Ustadz A".to_owned(),
            publisher: None,
            publish_year: Some(2025),
            isbn: Some("978-602-0001".to_owned()),
            ddc_code: None,
            shelf_location: None,
            language: None,
            description: None,
        },
    )
    .await?;
    assert_ne!(recreated.id, title.id);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn title_pagination_is_stable_with_equal_sort_keys(pool: PgPool) -> TestResult {
    let cats = list_categories(&pool).await?;
    let cat_id = cats[0].id;
    let mut created_ids = Vec::new();
    for idx in 0..5 {
        let row = create_title(
            &pool,
            CreateTitleInput {
                category_id: cat_id,
                title: format!("Buku Sama Tahun {idx}"),
                author: "Penulis".to_owned(),
                publisher: None,
                publish_year: Some(2026),
                isbn: None,
                ddc_code: None,
                shelf_location: None,
                language: None,
                description: None,
            },
        )
        .await?;
        created_ids.push(row.id);
    }

    let filter = ListTitlesFilter {
        search: Some("Buku Sama Tahun".to_owned()),
        category_id: None,
        available_only: false,
        sort_by: TitleSortBy::PublishYear,
        sort_order: SortOrder::Asc,
    };
    let p1 = list_titles(
        &pool,
        &filter,
        NormalizedPagination {
            page: 1,
            limit: 2,
            offset: 0,
        },
    )
    .await?;
    let p2 = list_titles(
        &pool,
        &filter,
        NormalizedPagination {
            page: 2,
            limit: 2,
            offset: 2,
        },
    )
    .await?;
    let p3 = list_titles(
        &pool,
        &filter,
        NormalizedPagination {
            page: 3,
            limit: 2,
            offset: 4,
        },
    )
    .await?;

    assert_eq!(p1.total, 5);
    let mut seen: Vec<Uuid> = p1
        .items
        .into_iter()
        .chain(p2.items)
        .chain(p3.items)
        .map(|item| item.id)
        .collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 5);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn copy_lifecycle_guards_borrowed_delete_and_hides_soft_deleted(pool: PgPool) -> TestResult {
    let cats = list_categories(&pool).await?;
    let title = create_title(
        &pool,
        CreateTitleInput {
            category_id: cats[0].id,
            title: "Matematika 7".to_owned(),
            author: "Tim".to_owned(),
            publisher: None,
            publish_year: Some(2025),
            isbn: None,
            ddc_code: None,
            shelf_location: Some("B-2".to_owned()),
            language: None,
            description: None,
        },
    )
    .await?;

    let copy = create_copy(
        &pool,
        title.id,
        CreateCopyInput {
            copy_code: "MTK-001".to_owned(),
            condition: CopyCondition::Good,
            acquisition_source: AcquisitionSource::Bos,
            acquired_at: None,
            notes: None,
        },
    )
    .await?;

    assert!(delete_title(&pool, title.id).await.is_err());
    let found = find_copy_by_code(&pool, "MTK-001").await?;
    assert_eq!(found.id, copy.id);

    assert!(
        update_copy(
            &pool,
            copy.id,
            UpdateCopyInput {
                status: Some(CopyStatus::Borrowed),
                ..UpdateCopyInput::default()
            },
        )
        .await
        .is_err()
    );

    sqlx::query("UPDATE book_copies SET status = 'BORROWED' WHERE id = $1")
        .bind(copy.id)
        .execute(&pool)
        .await?;
    assert!(
        update_copy(
            &pool,
            copy.id,
            UpdateCopyInput {
                status: Some(CopyStatus::Available),
                ..UpdateCopyInput::default()
            },
        )
        .await
        .is_err()
    );
    assert!(delete_copy(&pool, copy.id).await.is_err());

    sqlx::query("UPDATE book_copies SET status = 'AVAILABLE' WHERE id = $1")
        .bind(copy.id)
        .execute(&pool)
        .await?;
    delete_copy(&pool, copy.id).await?;
    assert!(list_copies_by_title(&pool, title.id).await?.is_empty());
    assert!(find_copy_by_code(&pool, "MTK-001").await.is_err());
    Ok(())
}
