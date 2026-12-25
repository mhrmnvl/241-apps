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

const MOMENTS: &str = "
    SELECT c.relname || ' needs ' || needed.name
    FROM pg_class c
    CROSS JOIN (VALUES ('created_at'), ('updated_at')) needed (name)
    WHERE c.relkind = 'r' AND c.relnamespace = 'public'::regnamespace
      AND EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'id')
      AND NOT EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = needed.name
                      AND a.attnotnull AND a.atthasdef AND a.atttypid = 'timestamptz'::regtype)
    ORDER BY 1";

const CHANGE_TRIGGER: &str = "
    SELECT c.relname || ' needs the trigger set_updated_at'
    FROM pg_class c
    JOIN pg_attribute a ON a.attrelid = c.oid AND a.attname = 'updated_at'
    WHERE c.relkind = 'r' AND c.relnamespace = 'public'::regnamespace
      AND NOT EXISTS (SELECT 1 FROM pg_trigger t WHERE t.tgrelid = c.oid AND t.tgname = 'set_updated_at')
    ORDER BY 1";

const REFERENCE_INDEXES: &str = "
    SELECT k.conrelid::regclass::text || '.' || a.attname || ' needs an index'
    FROM pg_constraint k
    JOIN pg_attribute a ON a.attrelid = k.conrelid AND a.attnum = k.conkey[1]
    WHERE k.contype = 'f' AND k.connamespace = 'public'::regnamespace
      AND NOT EXISTS (SELECT 1 FROM pg_index i WHERE i.indrelid = k.conrelid AND i.indkey[0] = k.conkey[1])
    ORDER BY 1";

async fn check(pool: PgPool) -> TestResult {
    for rule in [
        PERSON_COLUMNS,
        REUSABLE_CODES,
        STATUS_WORDS,
        MOMENTS,
        CHANGE_TRIGGER,
        REFERENCE_INDEXES,
    ] {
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

#[sqlx::test(migrations = "../../services/identity-service/migrations")]
async fn a_change_moves_updated_at_unless_the_change_sets_it(pool: PgPool) -> TestResult {
    let old = "2020-01-01T00:00:00Z";
    let religion: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO religions (name, created_at, updated_at)
         VALUES ('Contoh', $1::timestamptz, $1::timestamptz) RETURNING id",
    )
    .bind(old)
    .fetch_one(&pool)
    .await?;
    let moved = "SELECT updated_at > created_at FROM religions WHERE id = $1";

    sqlx::query("UPDATE religions SET name = 'Contoh 2' WHERE id = $1")
        .bind(religion)
        .execute(&pool)
        .await?;
    assert!(
        sqlx::query_scalar::<_, bool>(moved)
            .bind(religion)
            .fetch_one(&pool)
            .await?
    );

    sqlx::query("UPDATE religions SET updated_at = created_at WHERE id = $1")
        .bind(religion)
        .execute(&pool)
        .await?;
    assert!(
        !sqlx::query_scalar::<_, bool>(moved)
            .bind(religion)
            .fetch_one(&pool)
            .await?
    );
    Ok(())
}
