use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{DownloadDbRow, SELECT_COLUMNS};
use crate::modules::downloads::domain::DownloadRow;

pub(in crate::modules::downloads) struct CreateDownloadRecord<'a> {
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub file_key: &'a str,
    pub file_name: &'a str,
    pub size_bytes: i32,
    pub sort_order: i32,
    pub is_active: bool,
}

pub(in crate::modules::downloads) struct ReplacementFile<'a> {
    pub file_key: &'a str,
    pub file_name: &'a str,
    pub size_bytes: i32,
}

pub(in crate::modules::downloads) struct UpdateDownloadPatch<'a> {
    pub title: Option<&'a str>,
    pub description: &'a PatchField<String>,
    pub is_active: Option<bool>,
    pub file: Option<ReplacementFile<'a>>,
}

async fn lock_title_and_check(
    conn: &mut PgConnection,
    title: &str,
    except_id: Option<Uuid>,
) -> Result<(), AppError> {
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtext('admission_downloads_title:' || LOWER($1)))",
    )
    .bind(title)
    .execute(&mut *conn)
    .await?;
    let conflict: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM admission_downloads \
         WHERE LOWER(title) = LOWER($1) AND ($2::uuid IS NULL OR id <> $2) LIMIT 1",
    )
    .bind(title)
    .bind(except_id)
    .fetch_optional(&mut *conn)
    .await?;
    if conflict.is_some() {
        return Err(AppError::conflict(
            "DUPLICATE_DOWNLOAD_TITLE",
            "Judul berkas sudah ada",
        ));
    }
    Ok(())
}

pub(in crate::modules::downloads) async fn create_download(
    pool: &PgPool,
    input: &CreateDownloadRecord<'_>,
) -> Result<DownloadRow, AppError> {
    let mut tx = pool.begin().await?;
    lock_title_and_check(&mut tx, input.title, None).await?;
    let id = Uuid::new_v4();
    let row: DownloadDbRow = sqlx::query_as(
        "INSERT INTO admission_downloads \
            (id, title, description, file_key, file_name, size_bytes, sort_order, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         RETURNING id, title, description, file_key, file_name, size_bytes, sort_order, is_active, created_at, updated_at",
    )
    .bind(id)
    .bind(input.title)
    .bind(input.description)
    .bind(input.file_key)
    .bind(input.file_name)
    .bind(input.size_bytes)
    .bind(input.sort_order)
    .bind(input.is_active)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(DownloadRow::from(row))
}

pub(in crate::modules::downloads) async fn update_download(
    pool: &PgPool,
    id: Uuid,
    patch: &UpdateDownloadPatch<'_>,
) -> Result<(DownloadRow, Option<String>), AppError> {
    let mut tx = pool.begin().await?;
    if let Some(title) = patch.title {
        lock_title_and_check(&mut tx, title, Some(id)).await?;
    }
    let lock_sql = format!("{SELECT_COLUMNS} WHERE id = $1 FOR UPDATE");
    let current: DownloadDbRow = sqlx::query_as(sqlx::AssertSqlSafe(lock_sql))
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::not_found("Berkas tidak ditemukan"))?;

    let next_title = patch.title.unwrap_or(&current.title);
    let next_description = match patch.description {
        PatchField::Unchanged => current.description.as_deref(),
        PatchField::Clear => None,
        PatchField::Set(value) => Some(value.as_str()),
    };
    let next_is_active = patch.is_active.unwrap_or(current.is_active);
    let (next_key, next_name, next_size, superseded_key) = match patch.file {
        Some(ref file) => (
            file.file_key,
            file.file_name,
            file.size_bytes,
            Some(current.file_key.clone()),
        ),
        None => (
            current.file_key.as_str(),
            current.file_name.as_str(),
            current.size_bytes,
            None,
        ),
    };

    let updated: DownloadDbRow = sqlx::query_as(
        "UPDATE admission_downloads \
         SET title = $2, description = $3, file_key = $4, file_name = $5, size_bytes = $6, is_active = $7, updated_at = NOW() \
         WHERE id = $1 \
         RETURNING id, title, description, file_key, file_name, size_bytes, sort_order, is_active, created_at, updated_at",
    )
    .bind(id)
    .bind(next_title)
    .bind(next_description)
    .bind(next_key)
    .bind(next_name)
    .bind(next_size)
    .bind(next_is_active)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((DownloadRow::from(updated), superseded_key))
}

pub(in crate::modules::downloads) async fn reorder_downloads(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<(), AppError> {
    let orders: Vec<i32> = (1..=i32::try_from(ids.len()).unwrap_or(i32::MAX)).collect();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE admission_downloads AS d \
         SET sort_order = v.ord, updated_at = NOW() \
         FROM UNNEST($1::uuid[], $2::int4[]) AS v(id, ord) \
         WHERE d.id = v.id",
    )
    .bind(ids)
    .bind(&orders)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

pub(in crate::modules::downloads) async fn delete_download(
    pool: &PgPool,
    id: Uuid,
) -> Result<DownloadRow, AppError> {
    let sql = format!("{SELECT_COLUMNS} WHERE id = $1");
    let existing: Option<DownloadDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let row = existing.ok_or_else(|| AppError::not_found("Berkas tidak ditemukan"))?;
    let done = sqlx::query("DELETE FROM admission_downloads WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::not_found("Berkas tidak ditemukan"));
    }
    Ok(DownloadRow::from(row))
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::*;
    use crate::modules::downloads::repo::reader::{find_active, find_all, title_taken};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn enforces_unique_title_filters_active_reorders_and_deletes(pool: PgPool) -> TestResult {
        let first = create_download(
            &pool,
            &CreateDownloadRecord {
                title: "Brosur PPDB",
                description: Some("Ringkasan"),
                file_key: "admission-downloads/1.pdf",
                file_name: "brosur.pdf",
                size_bytes: 120,
                sort_order: 1,
                is_active: true,
            },
        )
        .await?;
        let second = create_download(
            &pool,
            &CreateDownloadRecord {
                title: "Formulir",
                description: None,
                file_key: "admission-downloads/2.pdf",
                file_name: "form.pdf",
                size_bytes: 80,
                sort_order: 2,
                is_active: false,
            },
        )
        .await?;

        assert!(title_taken(&pool, "brosur ppdb", None).await?);
        assert!(!title_taken(&pool, "brosur ppdb", Some(first.id)).await?);
        assert_eq!(find_all(&pool).await?.len(), 2);
        assert_eq!(find_active(&pool).await?.len(), 1);

        let conflict = create_download(
            &pool,
            &CreateDownloadRecord {
                title: "BROSUr ppdb",
                description: None,
                file_key: "admission-downloads/3.pdf",
                file_name: "dup.pdf",
                size_bytes: 50,
                sort_order: 3,
                is_active: true,
            },
        )
        .await
        .err()
        .ok_or("expected duplicate conflict")?;
        assert_eq!(conflict.status_code(), axum::http::StatusCode::CONFLICT);

        reorder_downloads(&pool, &[second.id, first.id]).await?;
        let reordered = find_all(&pool).await?;
        assert_eq!(reordered[0].id, second.id);
        assert_eq!(reordered[0].sort_order, 1);

        let (updated, superseded) = update_download(
            &pool,
            first.id,
            &UpdateDownloadPatch {
                title: Some("Brosur Baru"),
                description: &PatchField::Clear,
                is_active: Some(true),
                file: Some(ReplacementFile {
                    file_key: "admission-downloads/1b.pdf",
                    file_name: "brosur-v2.pdf",
                    size_bytes: 200,
                }),
            },
        )
        .await?;
        assert_eq!(updated.title, "Brosur Baru");
        assert_eq!(superseded.as_deref(), Some("admission-downloads/1.pdf"));

        let removed = delete_download(&pool, second.id).await?;
        assert_eq!(removed.file_key, "admission-downloads/2.pdf");
        assert_eq!(find_all(&pool).await?.len(), 1);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_metadata_and_file_updates_preserve_new_file_key(
        pool: PgPool,
    ) -> TestResult {
        let initial = create_download(
            &pool,
            &CreateDownloadRecord {
                title: "Panduan",
                description: Some("Lama"),
                file_key: "admission-downloads/old.pdf",
                file_name: "old.pdf",
                size_bytes: 100,
                sort_order: 1,
                is_active: true,
            },
        )
        .await?;

        let (meta_res, file_res) = tokio::join!(
            update_download(
                &pool,
                initial.id,
                &UpdateDownloadPatch {
                    title: Some("Panduan Revisi"),
                    description: &PatchField::Unchanged,
                    is_active: Some(false),
                    file: None,
                },
            ),
            update_download(
                &pool,
                initial.id,
                &UpdateDownloadPatch {
                    title: None,
                    description: &PatchField::Unchanged,
                    is_active: None,
                    file: Some(ReplacementFile {
                        file_key: "admission-downloads/new.pdf",
                        file_name: "new.pdf",
                        size_bytes: 250,
                    }),
                },
            ),
        );

        let (_, meta_superseded) = meta_res?;
        let (_, file_superseded) = file_res?;
        assert_eq!(meta_superseded, None);
        assert_eq!(
            file_superseded.as_deref(),
            Some("admission-downloads/old.pdf")
        );

        let final_row = crate::modules::downloads::repo::reader::find_by_id(&pool, initial.id)
            .await?
            .ok_or("missing download")?;
        assert_eq!(final_row.title, "Panduan Revisi");
        assert!(!final_row.is_active);
        assert_eq!(final_row.file_key, "admission-downloads/new.pdf");
        assert_eq!(final_row.file_name, "new.pdf");
        assert_eq!(final_row.size_bytes, 250);
        Ok(())
    }
}
