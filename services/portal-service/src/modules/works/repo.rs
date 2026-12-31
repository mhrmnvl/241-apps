use service_kit::error::AppError;
use service_kit::stored_as_text;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{WorkAdminDto, WorkDto, WorkFields, WorkKind};
use crate::shared::content::table::{ContentKind, ContentRow, ContentTable, PublicationRow};
use crate::shared::visibility::PUBLIC_MEDIA_PATH;

stored_as_text!(WorkKind);

impl ContentKind for WorkKind {
    const ALL: &'static [Self] = &[
        Self::Poem,
        Self::Calligraphy,
        Self::ShortStory,
        Self::ScienceProject,
        Self::Drawing,
        Self::BookReview,
    ];
}

#[derive(FromRow)]
pub(super) struct WorkRow {
    id: Uuid,
    kind: WorkKind,
    title: String,
    body: Option<String>,
    image_file_id: Option<Uuid>,
    image_alt_text: Option<String>,
    student_name: String,
    class_name: String,
    #[sqlx(flatten)]
    pub publication: PublicationRow,
}

impl ContentRow for WorkRow {
    const TABLE: ContentTable = ContentTable::Works;
    const COLUMNS: &'static str = "id, kind, title, body, image_file_id, image_alt_text,
        student_name, class_name,
        status, published_at, scheduled_at, version, created_at, updated_at, deleted_at";
}

impl From<WorkRow> for WorkAdminDto {
    fn from(row: WorkRow) -> Self {
        Self {
            id: row.id,
            kind: row.kind,
            title: row.title,
            body: row.body,
            image_file_id: row.image_file_id,
            image_alt_text: row.image_alt_text,
            student_name: row.student_name,
            class_name: row.class_name,
            publication: row.publication.into(),
        }
    }
}

#[derive(FromRow)]
pub(super) struct PublicWorkRow {
    id: Uuid,
    kind: WorkKind,
    title: String,
    body: Option<String>,
    image_file_id: Option<Uuid>,
    image_alt_text: Option<String>,
    student_name: String,
    class_name: String,
    published_at: jiff_sqlx::Timestamp,
}

impl ContentRow for PublicWorkRow {
    const TABLE: ContentTable = ContentTable::Works;
    const COLUMNS: &'static str = "id, kind, title, body, image_file_id, image_alt_text,
        student_name, class_name, published_at";
}

impl From<PublicWorkRow> for WorkDto {
    fn from(row: PublicWorkRow) -> Self {
        Self {
            id: row.id,
            kind: row.kind,
            title: row.title,
            body: row.body,
            image_url: row
                .image_file_id
                .map(|id| format!("{PUBLIC_MEDIA_PATH}/{id}")),
            image_alt_text: row.image_alt_text,
            student_name: row.student_name,
            class_name: row.class_name,
            published_at: row.published_at.into(),
        }
    }
}

pub(super) async fn insert_work_tx(
    tx: &mut Transaction<'_, Postgres>,
    created_by_id: Uuid,
    fields: &WorkFields,
) -> Result<Uuid, AppError> {
    let id = sqlx::query_scalar(
        "INSERT INTO portal_works
           (kind, title, body, image_file_id, image_alt_text, student_name, class_name, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id",
    )
    .bind(fields.kind)
    .bind(&fields.title)
    .bind(&fields.body)
    .bind(fields.image.as_ref().map(|image| image.file_id))
    .bind(fields.image.as_ref().map(|image| &image.alt_text))
    .bind(&fields.student_name)
    .bind(&fields.class_name)
    .bind(created_by_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(id)
}

pub(super) async fn update_work_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    fields: &WorkFields,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE portal_works
         SET kind = $2, title = $3, body = $4, image_file_id = $5, image_alt_text = $6,
             student_name = $7, class_name = $8, version = version + 1
         WHERE id = $1",
    )
    .bind(id)
    .bind(fields.kind)
    .bind(&fields.title)
    .bind(&fields.body)
    .bind(fields.image.as_ref().map(|image| image.file_id))
    .bind(fields.image.as_ref().map(|image| &image.alt_text))
    .bind(&fields.student_name)
    .bind(&fields.class_name)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
