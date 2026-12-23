mod common;

use std::time::Duration;

use assessment_service::modules::assessment::score_writer::{
    ScoreRow, ScoreSource, write_scores_tx,
};
use assessment_service::shared::classroom_lock::ClassScope;
use common::TestResult;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

const SOURCES: [ScoreSource; 7] = [
    ScoreSource::Teacher,
    ScoreSource::Supervisor,
    ScoreSource::Admin,
    ScoreSource::RdmImport,
    ScoreSource::ExamImport,
    ScoreSource::ExamSync,
    ScoreSource::ManualFinal,
];
const OLD_ACTOR: Uuid = Uuid::from_u128(1);
const NEW_ACTOR: Uuid = Uuid::from_u128(2);
const OLD_TIME: &str = "2026-01-02 03:04:05+00";

type Snapshot = (
    Option<f64>,
    Option<f64>,
    Option<Uuid>,
    Option<String>,
    Option<Uuid>,
    Option<String>,
    Option<String>,
    bool,
);

struct Class {
    pool: PgPool,
    scope: ClassScope,
    item: Uuid,
    final_item: Uuid,
    pupil: Uuid,
    classmate: Uuid,
}

impl Class {
    async fn new(pool: PgPool) -> Result<Self, sqlx::Error> {
        let (pupil, classmate) = (Uuid::new_v4(), Uuid::new_v4());
        Ok(Self {
            item: seed_item(&pool, 20.0, false).await?,
            final_item: seed_item(&pool, 100.0, true).await?,
            scope: ClassScope {
                classroom_id: Uuid::new_v4(),
                semester_id: Uuid::new_v4(),
                roster: vec![pupil, classmate],
            },
            pool,
            pupil,
            classmate,
        })
    }

    const fn item_for(&self, source: ScoreSource) -> Uuid {
        match source {
            ScoreSource::ManualFinal => self.final_item,
            _ => self.item,
        }
    }

    async fn write(&self, source: ScoreSource, rows: &[ScoreRow]) -> Result<usize, AppError> {
        self.write_to(self.item_for(source), source, rows).await
    }

    async fn write_to(
        &self,
        item: Uuid,
        source: ScoreSource,
        rows: &[ScoreRow],
    ) -> Result<usize, AppError> {
        let mut tx = self.pool.begin().await?;
        let written =
            write_scores_tx(&mut tx, &self.scope, item, source, Some(NEW_ACTOR), rows).await?;
        tx.commit().await?;
        Ok(written)
    }

    async fn seed(
        &self,
        item: Uuid,
        score: f64,
        adjusted: Option<f64>,
        corrected: bool,
    ) -> TestResult {
        sqlx::query(
            "INSERT INTO student_scores \
             (enrollment_id, assessment_item_id, score, adjusted_score, adjusted_by_id, adjusted_at, \
              note, corrected_by_id, corrected_at) \
             VALUES ($1, $2, $3, $4, CASE WHEN $4 IS NOT NULL THEN $5 END, \
              CASE WHEN $4 IS NOT NULL THEN $6::timestamptz END, 'Catatan lama', \
              CASE WHEN $7 THEN $5 END, CASE WHEN $7 THEN $6::timestamptz END)",
        )
        .bind(self.pupil)
        .bind(item)
        .bind(score)
        .bind(adjusted)
        .bind(OLD_ACTOR)
        .bind(OLD_TIME)
        .bind(corrected)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn snapshot(&self, item: Uuid) -> Result<Option<Snapshot>, sqlx::Error> {
        sqlx::query_as(
            "SELECT score, adjusted_score, adjusted_by_id, \
                    to_char(adjusted_at AT TIME ZONE 'UTC', 'YYYY-MM-DD'), \
                    corrected_by_id, to_char(corrected_at AT TIME ZONE 'UTC', 'YYYY-MM-DD'), \
                    note, deleted_at IS NOT NULL \
             FROM student_scores WHERE enrollment_id = $1 AND assessment_item_id = $2",
        )
        .bind(self.pupil)
        .bind(item)
        .fetch_optional(&self.pool)
        .await
    }

    async fn rows(&self) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar("SELECT COUNT(*) FROM student_scores")
            .fetch_one(&self.pool)
            .await
    }
}

async fn seed_item(pool: &PgPool, max: f64, is_final: bool) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO assessment_items \
         (teaching_assignment_id, name, type, max_score, is_final_override) \
         VALUES ($1, 'UH 1', 'FINAL', $2, $3) RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(max)
    .bind(is_final)
    .fetch_one(pool)
    .await
}

fn adjust(enrollment_id: Uuid, adjusted_score: PatchField<f64>) -> ScoreRow {
    ScoreRow {
        enrollment_id,
        score: PatchField::Unchanged,
        adjusted_score,
        note: PatchField::Unchanged,
    }
}

fn code_of(result: Result<usize, AppError>) -> String {
    match result {
        Ok(_) => "saved".to_owned(),
        Err(AppError::Conflict {
            code: Some(code), ..
        }) => code,
        Err(error) => error.to_string(),
    }
}

const PUBLISH: &str = "INSERT INTO report_cards (enrollment_id, is_published) VALUES ($1, TRUE)";

#[sqlx::test(migrations = "./migrations")]
async fn one_published_card_blocks_every_source_for_the_whole_class(pool: PgPool) -> TestResult {
    let class = Class::new(pool).await?;
    class.seed(class.item, 10.0, Some(12.0), true).await?;
    let before = class.snapshot(class.item).await?;
    sqlx::query(PUBLISH)
        .bind(class.classmate)
        .execute(&class.pool)
        .await?;
    for source in SOURCES {
        let result = class
            .write(source, &[ScoreRow::score(class.pupil, 15.0)])
            .await;
        assert_eq!(code_of(result), "CLASSROOM_LOCKED", "{source:?}");
    }
    assert_eq!(class.snapshot(class.item).await?, before);
    assert_eq!(class.rows().await?, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_write_that_waited_for_publishing_sees_the_lock(pool: PgPool) -> TestResult {
    let class = Class::new(pool).await?;
    let mut publishing = class.pool.begin().await?;
    let key = format!(
        "score-class:{}:{}",
        class.scope.classroom_id, class.scope.semester_id
    );
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(key)
        .execute(&mut *publishing)
        .await?;
    let rows = [ScoreRow::score(class.pupil, 15.0)];
    let write = class.write(ScoreSource::Teacher, &rows);
    tokio::pin!(write);
    let early = tokio::time::timeout(Duration::from_millis(500), &mut write).await;
    assert!(early.is_err());
    sqlx::query(PUBLISH)
        .bind(class.classmate)
        .execute(&mut *publishing)
        .await?;
    publishing.commit().await?;
    assert_eq!(code_of(write.await), "CLASSROOM_LOCKED");
    assert_eq!(class.rows().await?, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn invalid_rows_reject_the_whole_batch(pool: PgPool) -> TestResult {
    let class = Class::new(pool).await?;
    let valid = ScoreRow::score(class.classmate, 15.0);
    for bad in [
        ScoreRow::score(class.pupil, 20.5),
        ScoreRow::score(class.pupil, f64::NAN),
        adjust(class.pupil, PatchField::Set(20.5)),
        ScoreRow::score(Uuid::new_v4(), 15.0),
        valid.clone(),
    ] {
        let label = format!("{bad:?}");
        let result = class
            .write(ScoreSource::Teacher, &[valid.clone(), bad])
            .await;
        assert!(
            matches!(result, Err(AppError::BadRequest { .. })),
            "{label}: {result:?}"
        );
    }
    assert_eq!(class.rows().await?, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_deleted_score_stays_deleted_and_rolls_back_its_batch(pool: PgPool) -> TestResult {
    let class = Class::new(pool).await?;
    for item in [class.item, class.final_item] {
        class.seed(item, 10.0, None, false).await?;
    }
    sqlx::query("UPDATE student_scores SET deleted_at = NOW()")
        .execute(&class.pool)
        .await?;
    let before = class.snapshot(class.item).await?;
    for source in SOURCES {
        let rows = [
            ScoreRow::score(class.classmate, 15.0),
            ScoreRow::score(class.pupil, 15.0),
        ];
        assert_eq!(code_of(class.write(source, &rows).await), "SCORE_DELETED");
    }
    let clear = [adjust(class.pupil, PatchField::Clear)];
    assert_eq!(
        code_of(class.write(ScoreSource::Teacher, &clear).await),
        "saved"
    );
    assert_eq!(class.snapshot(class.item).await?, before);
    assert_eq!(class.rows().await?, 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_new_score_keeps_the_adjustment_and_only_supervision_is_recorded(
    pool: PgPool,
) -> TestResult {
    let class = Class::new(pool).await?;
    class.seed(class.item, 10.0, Some(12.0), true).await?;
    let day = Some("2026-01-02".to_owned());
    let note = Some("Catatan lama".to_owned());
    for (step, source) in SOURCES.into_iter().take(6).enumerate() {
        let score = 11.0 + f64::from(u8::try_from(step)?);
        sqlx::query(
            "UPDATE student_scores SET corrected_by_id = $1, corrected_at = $2::timestamptz",
        )
        .bind(OLD_ACTOR)
        .bind(OLD_TIME)
        .execute(&class.pool)
        .await?;
        class
            .write(source, &[ScoreRow::score(class.pupil, score)])
            .await?;
        let row = class.snapshot(class.item).await?.ok_or("missing score")?;
        assert_eq!(
            (row.0, row.1, row.2),
            (Some(score), Some(12.0), Some(OLD_ACTOR))
        );
        assert_eq!((&row.3, &row.6), (&day, &note));
        let supervised = source == ScoreSource::Supervisor;
        let corrector = if supervised { NEW_ACTOR } else { OLD_ACTOR };
        assert_eq!(row.4, Some(corrector), "{source:?}");
        assert_eq!(row.5 == day, !supervised, "{source:?}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn equal_values_change_nothing_and_clearing_removes_the_adjustment(
    pool: PgPool,
) -> TestResult {
    let class = Class::new(pool).await?;
    let clear = [adjust(class.pupil, PatchField::Clear)];
    class.write(ScoreSource::Teacher, &clear).await?;
    assert_eq!(class.rows().await?, 0);

    class.seed(class.item, 10.0, Some(0.0), true).await?;
    let before = class.snapshot(class.item).await?;
    let replay = ScoreRow {
        enrollment_id: class.pupil,
        score: PatchField::Set(10.0),
        adjusted_score: PatchField::Set(0.0),
        note: PatchField::Set("Catatan lama".to_owned()),
    };
    class.write(ScoreSource::Supervisor, &[replay]).await?;
    assert_eq!(class.snapshot(class.item).await?, before);

    class.write(ScoreSource::Teacher, &clear).await?;
    let row = class.snapshot(class.item).await?.ok_or("missing score")?;
    assert_eq!((row.0, row.1, row.2, row.3), (Some(10.0), None, None, None));
    class
        .write(
            ScoreSource::Teacher,
            &[adjust(class.pupil, PatchField::Set(14.0))],
        )
        .await?;
    let row = class.snapshot(class.item).await?.ok_or("missing score")?;
    assert_eq!(
        (row.1, row.2, row.4),
        (Some(14.0), Some(NEW_ACTOR), Some(OLD_ACTOR))
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_empty_note_never_blocks_the_next_exam_result(pool: PgPool) -> TestResult {
    let class = Class::new(pool).await?;
    class.seed(class.item, 10.0, None, false).await?;
    for stored in [None, Some("")] {
        sqlx::query("UPDATE student_scores SET score = 10, note = $1")
            .bind(stored)
            .execute(&class.pool)
            .await?;
        let mut untouched = ScoreRow::score(class.pupil, 10.0);
        untouched.note = PatchField::Set(String::new());
        class.write(ScoreSource::Supervisor, &[untouched]).await?;
        let rescored = [ScoreRow::score(class.pupil, 15.0)];
        class.write(ScoreSource::ExamSync, &rescored).await?;
        let row = class.snapshot(class.item).await?.ok_or("missing score")?;
        assert_eq!((row.0, row.4), (Some(15.0), None));
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn imports_never_replace_a_corrected_or_exam_owned_score(pool: PgPool) -> TestResult {
    let class = Class::new(pool).await?;
    class.seed(class.item, 10.0, None, true).await?;
    for source in [
        ScoreSource::RdmImport,
        ScoreSource::ExamImport,
        ScoreSource::ExamSync,
    ] {
        let replaced = class
            .write(source, &[ScoreRow::score(class.pupil, 15.0)])
            .await;
        assert_eq!(code_of(replaced), "SCORE_PROTECTED", "{source:?}");
        class
            .write(source, &[ScoreRow::score(class.pupil, 10.0)])
            .await?;
    }
    sqlx::query("UPDATE student_scores SET corrected_by_id = NULL, corrected_at = NULL")
        .execute(&class.pool)
        .await?;
    sqlx::query("UPDATE assessment_items SET exam_event_id = $1 WHERE id = $2")
        .bind(Uuid::new_v4())
        .bind(class.item)
        .execute(&class.pool)
        .await?;
    let rows = [ScoreRow::score(class.pupil, 15.0)];
    let taken_over = class.write(ScoreSource::RdmImport, &rows).await;
    assert_eq!(code_of(taken_over), "SCORE_PROTECTED");
    class.write(ScoreSource::ExamSync, &rows).await?;
    let row = class.snapshot(class.item).await?.ok_or("missing score")?;
    assert_eq!(row.0, Some(15.0));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_adjusted_manual_final_needs_review(pool: PgPool) -> TestResult {
    let class = Class::new(pool).await?;
    class
        .seed(class.final_item, 80.0, Some(85.0), false)
        .await?;
    let before = class.snapshot(class.final_item).await?;
    let clear = ScoreRow {
        score: PatchField::Clear,
        ..adjust(class.pupil, PatchField::Unchanged)
    };
    for bad in [ScoreRow::score(class.pupil, 90.0), clear] {
        let rows = [ScoreRow::score(class.classmate, 90.0), bad];
        let result = class.write(ScoreSource::ManualFinal, &rows).await;
        assert_eq!(code_of(result), "MANUAL_FINAL_REVIEW_REQUIRED");
    }
    let general = class
        .write_to(
            class.final_item,
            ScoreSource::Admin,
            &[adjust(class.classmate, PatchField::Set(70.0))],
        )
        .await;
    assert_eq!(code_of(general), "MANUAL_FINAL_REVIEW_REQUIRED");
    assert_eq!(class.snapshot(class.final_item).await?, before);
    assert_eq!(class.rows().await?, 1);
    class
        .write(
            ScoreSource::ManualFinal,
            &[ScoreRow::score(class.classmate, 90.0)],
        )
        .await?;
    Ok(())
}
