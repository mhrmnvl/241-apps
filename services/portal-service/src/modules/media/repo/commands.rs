use std::collections::HashSet;

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::MediaOwnerColumn;
use crate::shared::visibility::MediaUsageKind;

struct OwnerColumns {
    post: Option<Uuid>,
    agenda: Option<Uuid>,
    album: Option<Uuid>,
    page: Option<Uuid>,
    profile: Option<Uuid>,
}

fn owner_columns(column: MediaOwnerColumn, owner_id: Uuid) -> OwnerColumns {
    match column {
        MediaOwnerColumn::PostId => OwnerColumns {
            post: Some(owner_id),
            agenda: None,
            album: None,
            page: None,
            profile: None,
        },
        MediaOwnerColumn::AgendaId => OwnerColumns {
            post: None,
            agenda: Some(owner_id),
            album: None,
            page: None,
            profile: None,
        },
        MediaOwnerColumn::AlbumId => OwnerColumns {
            post: None,
            agenda: None,
            album: Some(owner_id),
            page: None,
            profile: None,
        },
        MediaOwnerColumn::PageId => OwnerColumns {
            post: None,
            agenda: None,
            album: None,
            page: Some(owner_id),
            profile: None,
        },
        MediaOwnerColumn::ProfileId => OwnerColumns {
            post: None,
            agenda: None,
            album: None,
            page: None,
            profile: Some(owner_id),
        },
    }
}

pub(crate) async fn delete_usages_for_owner_tx(
    tx: &mut Transaction<'_, Postgres>,
    column: MediaOwnerColumn,
    owner_id: Uuid,
) -> Result<(), AppError> {
    let sql = match column {
        MediaOwnerColumn::PostId => "DELETE FROM portal_media_usages WHERE post_id = $1",
        MediaOwnerColumn::AgendaId => "DELETE FROM portal_media_usages WHERE agenda_id = $1",
        MediaOwnerColumn::AlbumId => "DELETE FROM portal_media_usages WHERE album_id = $1",
        MediaOwnerColumn::PageId => "DELETE FROM portal_media_usages WHERE page_id = $1",
        MediaOwnerColumn::ProfileId => "DELETE FROM portal_media_usages WHERE profile_id = $1",
    };
    sqlx::query(sql).bind(owner_id).execute(&mut **tx).await?;
    Ok(())
}

pub(crate) async fn filter_active_file_ids_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<Vec<Uuid>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let found: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM files WHERE id = ANY($1) AND deleted_at IS NULL ORDER BY id ASC FOR SHARE",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;
    let active: HashSet<Uuid> = found.into_iter().collect();
    Ok(ids
        .iter()
        .copied()
        .filter(|id| active.contains(id))
        .collect())
}

pub(crate) async fn insert_usages_tx(
    tx: &mut Transaction<'_, Postgres>,
    column: MediaOwnerColumn,
    owner_id: Uuid,
    usages: &[(Uuid, MediaUsageKind)],
) -> Result<(), AppError> {
    if usages.is_empty() {
        return Ok(());
    }
    let file_ids: Vec<Uuid> = usages.iter().map(|(id, _)| *id).collect();
    let kinds: Vec<&str> = usages.iter().map(|(_, kind)| kind.as_str()).collect();
    let cols = owner_columns(column, owner_id);

    sqlx::query(
        "INSERT INTO portal_media_usages
         (file_id, kind, post_id, agenda_id, album_id, page_id, profile_id)
         SELECT u.file_id, u.kind, $3, $4, $5, $6, $7
         FROM UNNEST($1::uuid[], $2::varchar[]) AS u(file_id, kind)",
    )
    .bind(&file_ids)
    .bind(&kinds)
    .bind(cols.post)
    .bind(cols.agenda)
    .bind(cols.album)
    .bind(cols.page)
    .bind(cols.profile)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
