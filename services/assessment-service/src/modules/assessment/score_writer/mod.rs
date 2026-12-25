mod rules;
mod store;

use platform_core::error::{AppError, Refusal};
use platform_core::patch::PatchField;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use self::rules::{WriteContext, validate_rows};
use self::store::{StoredScore, load_item_tx, load_stored_tx, store_tx};
use crate::shared::classroom_lock::{ClassScope, ensure_class_unlocked_tx};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreSource {
    Teacher,
    Supervisor,
    Admin,
    RdmImport,
    ExamImport,
    ExamSync,
    ManualFinal,
}

impl ScoreSource {
    pub(super) const fn records_correction(self) -> bool {
        matches!(self, Self::Supervisor | Self::ManualFinal)
    }

    pub(super) const fn is_automatic(self) -> bool {
        matches!(self, Self::RdmImport | Self::ExamImport | Self::ExamSync)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScoreRow {
    pub enrollment_id: Uuid,
    pub score: PatchField<f64>,
    pub adjusted_score: PatchField<f64>,
    pub note: PatchField<String>,
}

impl ScoreRow {
    #[must_use]
    pub const fn score(enrollment_id: Uuid, score: f64) -> Self {
        Self {
            enrollment_id,
            score: PatchField::Set(score),
            adjusted_score: PatchField::Unchanged,
            note: PatchField::Unchanged,
        }
    }

    pub(super) fn sets_a_value(&self) -> bool {
        self.score.value().is_some()
            || self.adjusted_score.value().is_some()
            || self.note.value().is_some()
    }
}

pub(crate) async fn find_refused_rows(
    pool: &PgPool,
    item_id: Uuid,
    source: ScoreSource,
    rows: &[ScoreRow],
) -> Result<Vec<(usize, Refusal)>, AppError> {
    let mut tx = pool.begin().await?;
    let context = WriteContext {
        source,
        actor_id: None,
        item: load_item_tx(&mut tx, item_id).await?,
    };
    let stored = load_stored_tx(&mut tx, item_id, rows).await?;
    let mut refused = Vec::new();
    for (position, row) in rows.iter().enumerate() {
        let Some(current) = stored.get(&row.enrollment_id) else {
            continue;
        };
        match context.next_score(current, row) {
            Ok(_) => {}
            Err(AppError::Conflict(refusal)) => refused.push((position, refusal)),
            Err(other) => return Err(other),
        }
    }
    Ok(refused)
}

pub async fn write_scores_tx(
    tx: &mut Transaction<'_, Postgres>,
    class: &ClassScope,
    item_id: Uuid,
    source: ScoreSource,
    actor_id: Option<Uuid>,
    rows: &[ScoreRow],
) -> Result<usize, AppError> {
    ensure_class_unlocked_tx(tx, class).await?;
    let item = load_item_tx(tx, item_id).await?;
    if source == ScoreSource::ManualFinal && !item.is_final_override {
        return Err(AppError::internal(
            "manual finals must target the final override item",
        ));
    }
    validate_rows(class, item.max_score, rows)?;
    let stored = load_stored_tx(tx, item_id, rows).await?;
    let context = WriteContext {
        source,
        actor_id,
        item,
    };
    let absent = StoredScore::default();
    for row in rows {
        let current = stored.get(&row.enrollment_id).unwrap_or(&absent);
        let row = ScoreRow {
            note: row.note.clone().normalize(),
            ..row.clone()
        };
        if let Some(next) = context.next_score(current, &row)? {
            store_tx(tx, item_id, row.enrollment_id, &next).await?;
        }
    }
    Ok(rows.len())
}
