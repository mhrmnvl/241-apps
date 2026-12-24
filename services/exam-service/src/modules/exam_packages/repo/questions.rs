use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::exam_packages::domain::{ExamPackageDetail, PackageEdit};
use crate::modules::exam_packages::repo::reorder::POSITION_SHIFT;
use crate::modules::exam_packages::repo::{
    fetch_detail_in_tx, insert_questions_in_tx, lock_and_claim,
};
use crate::modules::questions::{NewQuestionInput, VersionFields};

pub(crate) async fn add_questions(
    pool: &PgPool,
    package_id: Uuid,
    edit: PackageEdit,
    questions: &[NewQuestionInput],
) -> Result<Option<ExamPackageDetail>, AppError> {
    let mut tx = pool.begin().await?;
    if !lock_and_claim(&mut tx, package_id, edit).await? {
        tx.rollback().await?;
        return Ok(None);
    }
    insert_questions_in_tx(&mut tx, package_id, questions).await?;
    let detail = fetch_detail_in_tx(&mut tx, package_id).await?;
    tx.commit().await?;
    Ok(Some(detail))
}

async fn insert_version_and_pin(
    tx: &mut Transaction<'_, Postgres>,
    package_id: Uuid,
    question_id: Uuid,
    version: i32,
    fields: &VersionFields,
    created_by_id: Uuid,
) -> Result<(), AppError> {
    let content_json = serde_json::to_value(&fields.content)
        .map_err(|err| AppError::internal(format!("serialize question content: {err}")))?;
    sqlx::query(
        "INSERT INTO question_versions (question_id, number, body_html, content, points, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(question_id)
    .bind(version)
    .bind(&fields.body_html)
    .bind(&content_json)
    .bind(fields.points)
    .bind(created_by_id)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "UPDATE exam_package_items SET question_version = $3 WHERE package_id = $1 AND question_id = $2",
    )
    .bind(package_id)
    .bind(question_id)
    .bind(version)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn change_question(
    pool: &PgPool,
    package_id: Uuid,
    edit: PackageEdit,
    question_id: Uuid,
    expected_revision: i32,
    fields: &VersionFields,
    created_by_id: Uuid,
) -> Result<Option<ExamPackageDetail>, AppError> {
    let mut tx = pool.begin().await?;
    if !lock_and_claim(&mut tx, package_id, edit).await? {
        tx.rollback().await?;
        return Ok(None);
    }
    let next_version: Option<i32> = sqlx::query_scalar(
        "UPDATE questions
         SET current_version = current_version + 1, revision = revision + 1, updated_at = now()
         WHERE id = $1 AND package_id = $2 AND deleted_at IS NULL AND revision = $3
         RETURNING current_version",
    )
    .bind(question_id)
    .bind(package_id)
    .bind(expected_revision)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(version) = next_version else {
        tx.rollback().await?;
        return Ok(None);
    };
    insert_version_and_pin(
        &mut tx,
        package_id,
        question_id,
        version,
        fields,
        created_by_id,
    )
    .await?;
    let detail = fetch_detail_in_tx(&mut tx, package_id).await?;
    tx.commit().await?;
    Ok(Some(detail))
}

pub(crate) async fn remove_question(
    pool: &PgPool,
    package_id: Uuid,
    edit: PackageEdit,
    question_id: Uuid,
) -> Result<Option<ExamPackageDetail>, AppError> {
    let mut tx = pool.begin().await?;
    if !lock_and_claim(&mut tx, package_id, edit).await? {
        tx.rollback().await?;
        return Ok(None);
    }
    let item: Option<(Uuid, i32)> = sqlx::query_as(
        "SELECT id, position FROM exam_package_items WHERE package_id = $1 AND question_id = $2",
    )
    .bind(package_id)
    .bind(question_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((item_id, removed_pos)) = item else {
        tx.rollback().await?;
        return Ok(None);
    };
    sqlx::query("DELETE FROM exam_package_items WHERE id = $1")
        .bind(item_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE questions SET deleted_at = now(), updated_at = now() WHERE id = $1")
        .bind(question_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE exam_package_items
         SET position = position + $3
         WHERE package_id = $1 AND position > $2",
    )
    .bind(package_id)
    .bind(removed_pos)
    .bind(POSITION_SHIFT)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE exam_package_items
         SET position = position - $2
         WHERE package_id = $1 AND position > $3",
    )
    .bind(package_id)
    .bind(POSITION_SHIFT + 1)
    .bind(POSITION_SHIFT)
    .execute(&mut *tx)
    .await?;
    let detail = fetch_detail_in_tx(&mut tx, package_id).await?;
    tx.commit().await?;
    Ok(Some(detail))
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::exam_packages::domain::ExamPackageStatus;
    use crate::modules::exam_packages::repo::mutations::{NewExamPackageInput, create_package};
    use crate::modules::exam_packages::repo::read::find_by_id;
    use crate::modules::questions::{
        BooleanAnswer, QuestionContent, QuestionType, TrueFalseContent, find_question_by_id,
    };

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn tf_fields(html: &str, value: bool) -> VersionFields {
        VersionFields {
            body_html: html.to_owned(),
            content: QuestionContent::TrueFalse(TrueFalseContent {
                answer: BooleanAnswer { value },
            }),
            points: 2.0,
        }
    }

    async fn seed_tf_package(
        pool: &PgPool,
        user: Uuid,
    ) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
        let pkg = create_package(
            pool,
            &NewExamPackageInput {
                title: "Race Pkg".to_owned(),
                subject_id: Uuid::new_v4(),
                grade_id: Uuid::new_v4(),
                created_by_id: user,
            },
        )
        .await?;
        let draft = PackageEdit {
            expected: ExamPackageStatus::Draft,
            next: ExamPackageStatus::Draft,
        };
        let added = add_questions(
            pool,
            pkg.package.id,
            draft,
            &[NewQuestionInput {
                package_id: pkg.package.id,
                subject_id: pkg.package.subject_id,
                grade_id: pkg.package.grade_id,
                author_employee_id: Uuid::new_v4(),
                question_type: QuestionType::TrueFalse,
                created_by_id: user,
                body_html: "<p>v1</p>".to_owned(),
                content: QuestionContent::TrueFalse(TrueFalseContent {
                    answer: BooleanAnswer { value: true },
                }),
                points: 2.0,
                copied_from_question_id: None,
                copied_from_version: None,
            }],
        )
        .await?
        .ok_or("added")?;
        Ok((pkg.package.id, added.items[0].question_id))
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn optimistic_revision_race_lets_only_one_edit_succeed(pool: PgPool) -> TestResult {
        let user = Uuid::new_v4();
        let (pkg_id, qid) = seed_tf_package(&pool, user).await?;
        let draft = PackageEdit {
            expected: ExamPackageStatus::Draft,
            next: ExamPackageStatus::Draft,
        };
        let f_a = tf_fields("<p>A</p>", true);
        let f_b = tf_fields("<p>B</p>", false);
        let (r1, r2) = tokio::join!(
            change_question(&pool, pkg_id, draft, qid, 1, &f_a, user),
            change_question(&pool, pkg_id, draft, qid, 1, &f_b, user),
        );
        let wins = [r1?.is_some(), r2?.is_some()]
            .into_iter()
            .filter(|&b| b)
            .count();
        assert_eq!(wins, 1);
        let stored = find_question_by_id(&pool, qid).await?.ok_or("stored")?;
        assert_eq!(stored.current_version, 2);
        assert_eq!(stored.revision, 2);

        sqlx::query("UPDATE exam_packages SET status = 'APPROVED' WHERE id = $1")
            .bind(pkg_id)
            .execute(&pool)
            .await?;
        let stale = change_question(
            &pool,
            pkg_id,
            PackageEdit {
                expected: ExamPackageStatus::Approved,
                next: ExamPackageStatus::Draft,
            },
            qid,
            1,
            &f_a,
            user,
        )
        .await?;
        assert!(stale.is_none());
        let after = find_by_id(&pool, pkg_id).await?.ok_or("after")?;
        assert_eq!(after.package.status, ExamPackageStatus::Approved);
        Ok(())
    }
}
