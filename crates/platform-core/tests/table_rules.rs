use sqlx::PgPool;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PERSON_COLUMNS: &str = "
    SELECT table_name || '.' || column_name || ' must end in _by_id'
    FROM information_schema.columns
    WHERE table_schema = 'public' AND data_type = 'uuid'
      AND column_name ~ '(^|_)by(_user_id)?$'
    ORDER BY 1";

const REUSABLE_CODES: &str = "
    SELECT i.indexrelid::regclass::text || ' must skip deleted rows'
    FROM pg_index i
    JOIN pg_class c ON c.oid = i.indrelid AND c.relnamespace = 'public'::regnamespace
    WHERE i.indisunique AND i.indpred IS NULL
      AND c.relname <> 'presence_credentials'
      AND EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid
                  AND a.attnum = ANY (i.indkey) AND a.attname = 'code')
      AND EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'deleted_at')
    ORDER BY 1";

const STATUS_WORDS: &str = "
    SELECT conrelid::regclass::text || ' uses another word for VOIDED, COMPLETED or CANCELLED'
    FROM pg_constraint
    WHERE contype = 'c' AND connamespace = 'public'::regnamespace
      AND pg_get_constraintdef(oid) ~ '''(VOID|DONE|FINISHED|CANCELED)'''
    ORDER BY 1";

async fn check(pool: PgPool) -> TestResult {
    for rule in [PERSON_COLUMNS, REUSABLE_CODES, STATUS_WORDS] {
        let broken: Vec<String> = sqlx::query_scalar(rule).fetch_all(&pool).await?;
        assert!(broken.is_empty(), "{broken:#?}");
    }
    Ok(())
}

#[sqlx::test(migrations = "../../services/academic-service/migrations")]
async fn academic_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/admission-service/migrations")]
async fn admission_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/assessment-service/migrations")]
async fn assessment_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/correspondence-service/migrations")]
async fn correspondence_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/counseling-service/migrations")]
async fn counseling_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/employee-service/migrations")]
async fn employee_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/exam-service/migrations")]
async fn exam_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/finance-service/migrations")]
async fn finance_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/identity-service/migrations")]
async fn identity_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/inventory-service/migrations")]
async fn inventory_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/library-service/migrations")]
async fn library_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/portal-service/migrations")]
async fn portal_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/presence-service/migrations")]
async fn presence_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}

#[sqlx::test(migrations = "../../services/student-service/migrations")]
async fn student_follows_the_table_rules(pool: PgPool) -> TestResult {
    check(pool).await
}
