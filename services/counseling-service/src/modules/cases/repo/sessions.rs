use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::cases::domain::{SessionMethod, UpdateSessionInput};
use crate::modules::cases::repo::queries::ensure_active_case_exists;
use crate::modules::cases::repo::{NewSession, SessionRecord, SessionRecordRow};

const SESSION_COLUMNS: &str = "
    id, case_id, session_date, session_time, method, location,
    attendees_summary, confidential_notes, assessment, action_plan,
    next_follow_up_date, counselor_user_id, created_at, updated_at
";

pub(in crate::modules::cases) async fn list_for_case(
    pool: &PgPool,
    case_id: Uuid,
) -> Result<Vec<SessionRecord>, AppError> {
    ensure_active_case_exists(pool, case_id).await?;
    let sql = format!(
        "SELECT {SESSION_COLUMNS}
         FROM counseling_sessions
         WHERE case_id = $1 AND deleted_at IS NULL
         ORDER BY session_date DESC, created_at DESC, id ASC"
    );
    let rows: Vec<SessionRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(case_id)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(SessionRecord::try_from).collect()
}

pub(in crate::modules::cases) async fn insert_session(
    pool: &PgPool,
    case_id: Uuid,
    row: &NewSession<'_>,
) -> Result<SessionRecord, AppError> {
    let mut tx = pool.begin().await?;
    let active_case: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM counseling_cases WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(case_id)
    .fetch_optional(&mut *tx)
    .await?;
    if active_case.is_none() {
        return Err(AppError::not_found("Kasus konseling tidak ditemukan"));
    }

    let sql = format!(
        "INSERT INTO counseling_sessions
            (case_id, session_date, session_time, method, location, attendees_summary,
             confidential_notes, assessment, action_plan, next_follow_up_date, counselor_user_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING {SESSION_COLUMNS}"
    );
    let created: SessionRecordRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(case_id)
        .bind(jiff_sqlx::Date::from(row.session_date))
        .bind(row.session_time)
        .bind(row.method.as_db())
        .bind(row.location)
        .bind(row.attendees_summary)
        .bind(row.confidential_notes)
        .bind(row.assessment)
        .bind(row.action_plan)
        .bind((row.next_follow_up_date).map(jiff_sqlx::Date::from))
        .bind(row.counselor_user_id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    SessionRecord::try_from(created)
}

pub(in crate::modules::cases) async fn update_session(
    pool: &PgPool,
    case_id: Uuid,
    session_id: Uuid,
    input: &UpdateSessionInput,
) -> Result<SessionRecord, AppError> {
    let row: Option<SessionRecordRow> = sqlx::query_as(
        "UPDATE counseling_sessions cs
         SET session_date = COALESCE($3, cs.session_date),
             session_time = CASE WHEN $4 THEN $5 ELSE cs.session_time END,
             method = COALESCE($6, cs.method),
             location = CASE WHEN $7 THEN $8 ELSE cs.location END,
             attendees_summary = CASE WHEN $9 THEN $10 ELSE cs.attendees_summary END,
             confidential_notes = COALESCE($11, cs.confidential_notes),
             assessment = CASE WHEN $12 THEN $13 ELSE cs.assessment END,
             action_plan = CASE WHEN $14 THEN $15 ELSE cs.action_plan END,
             next_follow_up_date = CASE WHEN $16 THEN $17 ELSE cs.next_follow_up_date END,
             counselor_user_id = COALESCE($18, cs.counselor_user_id),
             updated_at = now()
         FROM counseling_cases cc
         WHERE cs.id = $1
           AND cs.case_id = $2
           AND cs.deleted_at IS NULL
           AND cc.id = cs.case_id
           AND cc.deleted_at IS NULL
         RETURNING cs.id, cs.case_id, cs.session_date, cs.session_time, cs.method, cs.location,
                   cs.attendees_summary, cs.confidential_notes, cs.assessment, cs.action_plan,
                   cs.next_follow_up_date, cs.counselor_user_id, cs.created_at, cs.updated_at",
    )
    .bind(session_id)
    .bind(case_id)
    .bind((input.session_date).map(jiff_sqlx::Date::from))
    .bind(input.session_time.is_changed())
    .bind(input.session_time.value())
    .bind(input.method.map(SessionMethod::as_db))
    .bind(input.location.is_changed())
    .bind(input.location.value())
    .bind(input.attendees_summary.is_changed())
    .bind(input.attendees_summary.value())
    .bind(&input.confidential_notes)
    .bind(input.assessment.is_changed())
    .bind(input.assessment.value())
    .bind(input.action_plan.is_changed())
    .bind(input.action_plan.value())
    .bind(input.next_follow_up_date.is_changed())
    .bind((input.next_follow_up_date.value().copied()).map(jiff_sqlx::Date::from))
    .bind(input.counselor_user_id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Catatan sesi konseling tidak ditemukan"))?;
    SessionRecord::try_from(row)
}

pub(in crate::modules::cases) async fn soft_delete_session(
    pool: &PgPool,
    case_id: Uuid,
    session_id: Uuid,
) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE counseling_sessions cs
         SET deleted_at = now(), updated_at = now()
         FROM counseling_cases cc
         WHERE cs.id = $1
           AND cs.case_id = $2
           AND cs.deleted_at IS NULL
           AND cc.id = cs.case_id
           AND cc.deleted_at IS NULL",
    )
    .bind(session_id)
    .bind(case_id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found(
            "Catatan sesi konseling tidak ditemukan",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use platform_core::patch::PatchField;

    use super::*;
    use crate::modules::cases::domain::CreateSessionInput;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_case(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
        sqlx::query_scalar(
            "INSERT INTO counseling_cases
                (case_number, student_id, student_user_id, student_name_snapshot,
                 category, source, title, status, opened_on, created_by_user_id)
             VALUES ('BK-2026-9901', $1, $2, 'Santri Sesi', 'PERSONAL', 'STUDENT_REQUEST',
                     'Kasus Sesi', 'OPEN', '2026-08-12', $2)
             RETURNING id",
        )
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .fetch_one(pool)
        .await
    }

    fn session_input(day: i8, notes: &str, counselor_id: Uuid) -> CreateSessionInput {
        CreateSessionInput {
            session_date: jiff::civil::date(2026, 8, day),
            session_time: Some("08:30".to_owned()),
            method: SessionMethod::Individual,
            location: Some("Ruang BK".to_owned()),
            attendees_summary: None,
            confidential_notes: notes.to_owned(),
            assessment: None,
            action_plan: None,
            next_follow_up_date: None,
            counselor_user_id: Some(counselor_id),
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn sessions_crud_orders_deterministically_and_respects_soft_deleted_case(
        pool: PgPool,
    ) -> TestResult {
        let case_id = seed_case(&pool).await?;
        let counselor_id = Uuid::new_v4();
        let in1 = session_input(12, "Sesi awal", counselor_id);
        let in2 = session_input(15, "Sesi lanjutan", counselor_id);
        let s1 =
            insert_session(&pool, case_id, &NewSession::from_input(&in1, counselor_id)).await?;
        let s2 =
            insert_session(&pool, case_id, &NewSession::from_input(&in2, counselor_id)).await?;
        let listed = list_for_case(&pool, case_id).await?;
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].id, s2.id);
        assert_eq!(listed[1].id, s1.id);

        let updated = update_session(
            &pool,
            case_id,
            s1.id,
            &UpdateSessionInput {
                confidential_notes: Some("Catatan diperbarui".to_owned()),
                assessment: PatchField::Set("Membaik".to_owned()),
                ..UpdateSessionInput::default()
            },
        )
        .await?;
        assert_eq!(updated.confidential_notes, "Catatan diperbarui");
        soft_delete_session(&pool, case_id, s1.id).await?;
        assert_eq!(list_for_case(&pool, case_id).await?.len(), 1);
        sqlx::query("UPDATE counseling_cases SET deleted_at = now() WHERE id = $1")
            .bind(case_id)
            .execute(&pool)
            .await?;
        assert_eq!(
            list_for_case(&pool, case_id)
                .await
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::NOT_FOUND)
        );
        Ok(())
    }
}
