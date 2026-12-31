use service_kit::error::AppError;
use service_kit::stored_as_text;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{CreateStoryRequest, StoryAdminDto, StoryDto, StoryKind};
use crate::shared::content::table::{ContentKind, ContentRow, ContentTable, PublicationRow};

stored_as_text!(StoryKind);

impl ContentKind for StoryKind {
    const ALL: &'static [Self] = &[Self::Student, Self::Parent, Self::Alumni];
}

#[derive(FromRow)]
pub(super) struct StoryRow {
    id: Uuid,
    kind: StoryKind,
    body: String,
    name: String,
    detail: String,
    #[sqlx(flatten)]
    pub publication: PublicationRow,
}

impl ContentRow for StoryRow {
    const TABLE: ContentTable = ContentTable::Stories;
    const COLUMNS: &'static str = "id, kind, body, name, detail,
        status, published_at, scheduled_at, version, created_at, updated_at, deleted_at";
}

impl From<StoryRow> for StoryAdminDto {
    fn from(row: StoryRow) -> Self {
        Self {
            id: row.id,
            kind: row.kind,
            body: row.body,
            name: row.name,
            detail: row.detail,
            publication: row.publication.into(),
        }
    }
}

#[derive(FromRow)]
pub(super) struct PublicStoryRow {
    id: Uuid,
    kind: StoryKind,
    body: String,
    name: String,
    detail: String,
    published_at: jiff_sqlx::Timestamp,
}

impl ContentRow for PublicStoryRow {
    const TABLE: ContentTable = ContentTable::Stories;
    const COLUMNS: &'static str = "id, kind, body, name, detail, published_at";
}

impl From<PublicStoryRow> for StoryDto {
    fn from(row: PublicStoryRow) -> Self {
        Self {
            id: row.id,
            kind: row.kind,
            body: row.body,
            name: row.name,
            detail: row.detail,
            published_at: row.published_at.into(),
        }
    }
}

pub(super) async fn insert_story_tx(
    tx: &mut Transaction<'_, Postgres>,
    created_by_id: Uuid,
    fields: &CreateStoryRequest,
) -> Result<Uuid, AppError> {
    let id = sqlx::query_scalar(
        "INSERT INTO portal_stories (kind, body, name, detail, created_by_id)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id",
    )
    .bind(fields.kind)
    .bind(&fields.body)
    .bind(&fields.name)
    .bind(&fields.detail)
    .bind(created_by_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(id)
}

pub(super) async fn update_story_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    fields: &CreateStoryRequest,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE portal_stories
         SET kind = $2, body = $3, name = $4, detail = $5, version = version + 1
         WHERE id = $1",
    )
    .bind(id)
    .bind(fields.kind)
    .bind(&fields.body)
    .bind(&fields.name)
    .bind(&fields.detail)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
