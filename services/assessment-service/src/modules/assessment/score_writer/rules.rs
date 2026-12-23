use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::store::{NextScore, StoredScore, TargetItem};
use super::{ScoreRow, ScoreSource};
use crate::modules::assessment::domain::assert_score_in_range;
use crate::shared::classroom_lock::ClassScope;

pub(super) struct WriteContext {
    pub(super) source: ScoreSource,
    pub(super) actor_id: Option<Uuid>,
    pub(super) item: TargetItem,
}

pub(super) fn deleted_score() -> AppError {
    AppError::conflict(
        "SCORE_DELETED",
        "Ada nilai yang sudah dihapus di penilaian ini. Tidak ada nilai yang disimpan.",
    )
}

fn protected_score() -> AppError {
    AppError::conflict(
        "SCORE_PROTECTED",
        "Ada nilai yang sudah dikoreksi atau berasal dari ujian. Tidak ada nilai yang disimpan.",
    )
}

fn manual_final_review() -> AppError {
    AppError::conflict(
        "MANUAL_FINAL_REVIEW_REQUIRED",
        "Nilai akhir manual ini memiliki nilai ubah yang perlu ditinjau. Tidak ada nilai yang disimpan.",
    )
}

fn same_score(left: Option<f64>, right: Option<f64>) -> bool {
    left.map(f64::to_bits) == right.map(f64::to_bits)
}

fn patched<T: Clone>(patch: &PatchField<T>, current: Option<&T>) -> Option<T> {
    match patch {
        PatchField::Unchanged => current.cloned(),
        PatchField::Clear => None,
        PatchField::Set(value) => Some(value.clone()),
    }
}

impl WriteContext {
    fn assert_source_may_change(
        &self,
        stored: &StoredScore,
        score_changed: bool,
        adjustment_changed: bool,
    ) -> Result<(), AppError> {
        if self.item.is_final_override && adjustment_changed {
            return Err(manual_final_review());
        }
        if !self.source.is_automatic() || !score_changed || stored.score.is_none() {
            return Ok(());
        }
        let corrected_in_place =
            stored.corrected_by_id.is_some() && stored.adjusted_score.is_none();
        let owned_by_exam =
            self.source == ScoreSource::RdmImport && self.item.exam_event_id.is_some();
        if corrected_in_place || owned_by_exam {
            return Err(protected_score());
        }
        Ok(())
    }

    pub(super) fn next_score(
        &self,
        stored: &StoredScore,
        row: &ScoreRow,
    ) -> Result<Option<NextScore>, AppError> {
        if stored.is_deleted {
            return if row.sets_a_value() {
                Err(deleted_score())
            } else {
                Ok(None)
            };
        }
        if self.source == ScoreSource::ManualFinal && row.score.is_changed() && stored.is_adjusted {
            return Err(manual_final_review());
        }
        let score = patched(&row.score, stored.score.as_ref());
        let adjusted_score = patched(&row.adjusted_score, stored.adjusted_score.as_ref());
        let note = patched(&row.note, stored.note.as_ref());
        let score_changed = !same_score(score, stored.score);
        let adjustment_changed = !same_score(adjusted_score, stored.adjusted_score);
        self.assert_source_may_change(stored, score_changed, adjustment_changed)?;
        if !score_changed && !adjustment_changed && note == stored.note {
            return Ok(None);
        }
        let correction_changed = self.source.records_correction();
        Ok(Some(NextScore {
            score,
            adjusted_score,
            adjusted_by_id: if adjustment_changed {
                adjusted_score.and(self.actor_id)
            } else {
                stored.adjusted_by_id
            },
            adjustment_changed,
            note,
            corrected_by_id: if correction_changed {
                self.actor_id
            } else {
                stored.corrected_by_id
            },
            correction_changed,
        }))
    }
}

pub(super) fn validate_rows(
    class: &ClassScope,
    max_score: f64,
    rows: &[ScoreRow],
) -> Result<(), AppError> {
    let roster: HashSet<Uuid> = class.roster.iter().copied().collect();
    let mut seen = HashSet::with_capacity(rows.len());
    for row in rows {
        if !seen.insert(row.enrollment_id) {
            return Err(AppError::bad_request(
                "Setiap santri hanya boleh muncul sekali dalam satu permintaan",
            ));
        }
        if !roster.contains(&row.enrollment_id) {
            return Err(AppError::bad_request(
                "Sebagian santri bukan anggota aktif kelas dan semester penilaian ini",
            ));
        }
        assert_score_in_range(row.score.value().copied(), max_score)?;
        assert_score_in_range(row.adjusted_score.value().copied(), max_score)?;
    }
    Ok(())
}
