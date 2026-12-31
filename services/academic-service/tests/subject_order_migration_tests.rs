use sqlx::PgPool;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EARLIER: [&str; 6] = [
    include_str!("../migrations/0001_create_academic_schema.sql"),
    include_str!("../migrations/0002_time_slot_order_per_type.sql"),
    include_str!("../migrations/0003_add_semester_type_code.sql"),
    include_str!("../migrations/0004_created_and_updated_moments.sql"),
    include_str!("../migrations/0005_index_references.sql"),
    include_str!("../migrations/0006_calendar_type_holiday_mark.sql"),
];
const ADDED: &str = include_str!("../migrations/0007_create_subject_groups.sql");

const PAI: Option<&str> = Some("Pendidikan Agama Islam");
const LOCAL: Option<&str> = Some("Muatan Lokal");
const BOARDING: Option<&str> = Some("Mapel Kepesantrenan");

const PRINTED_TODAY: [(&str, Option<&str>); 32] = [
    ("Al-Qur'an Hadits", PAI),
    ("Akidah Akhlak", PAI),
    ("Fikih", PAI),
    ("Sejarah Kebudayaan Islam", PAI),
    ("Bahasa Arab", None),
    ("Pendidikan Pancasila dan Kewarganegaraan", None),
    ("Bahasa Indonesia", None),
    ("Matematika", None),
    ("Ilmu Pengetahuan Alam", None),
    ("Ilmu Pengetahuan Sosial", None),
    ("Bahasa Inggris", None),
    ("Pendidikan Jasmani, Olahraga, dan Kesehatan", None),
    ("Informatika", None),
    ("Prakarya", None),
    ("Bahasa Sunda", LOCAL),
    ("Tahfidz", LOCAL),
    ("Balaghoh", BOARDING),
    ("Bimbingan Konseling", BOARDING),
    ("Hadits", BOARDING),
    ("Kejam'iyyahan", BOARDING),
    ("Muatan Umum (Tingkat 8)", BOARDING),
    ("Muatan Umum (Tingkat 9)", BOARDING),
    ("Mustholah Hadits", BOARDING),
    ("Muthola'ah", BOARDING),
    ("Nahwu", BOARDING),
    ("Seni Budaya", BOARDING),
    ("Shorof", BOARDING),
    ("Syariah / Faroidh", BOARDING),
    ("Tafsir Al-Qur'an", BOARDING),
    ("Tajwid / Tahsin", BOARDING),
    ("Tauhid", BOARDING),
    ("Ushul Fiqih", BOARDING),
];
const DELETED: [&str; 4] = [
    "Bimbingan Konseling",
    "Muatan Umum (Tingkat 8)",
    "Muatan Umum (Tingkat 9)",
    "Seni Budaya",
];

async fn migrate_to_six(pool: &PgPool) -> TestResult {
    for migration in EARLIER {
        sqlx::raw_sql(migration).execute(pool).await?;
    }
    Ok(())
}

async fn places(pool: &PgPool) -> Result<Vec<(String, Option<String>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT s.name, g.name FROM subjects s LEFT JOIN subject_groups g ON g.id = s.group_id
         ORDER BY COALESCE(g.sort_order, s.sort_order), s.sort_order",
    )
    .fetch_all(pool)
    .await
}

#[sqlx::test(migrations = false)]
async fn the_subjects_take_the_groups_and_the_order_of_the_printed_report_card(
    pool: PgPool,
) -> TestResult {
    migrate_to_six(&pool).await?;
    for (name, _) in PRINTED_TODAY.iter().rev() {
        sqlx::query(
            "INSERT INTO subjects (name, deleted_at)
             VALUES ($1, CASE WHEN $2 THEN now() END)",
        )
        .bind(name)
        .bind(DELETED.contains(name))
        .execute(&pool)
        .await?;
    }
    sqlx::raw_sql(ADDED).execute(&pool).await?;

    let expected: Vec<(String, Option<String>)> = PRINTED_TODAY
        .iter()
        .map(|(name, group)| ((*name).to_owned(), group.map(str::to_owned)))
        .collect();
    assert_eq!(places(&pool).await?, expected);
    let in_use: Vec<(Option<String>, i64)> = sqlx::query_as(
        "SELECT g.name, COUNT(*) FROM subjects s LEFT JOIN subject_groups g ON g.id = s.group_id
         WHERE s.deleted_at IS NULL GROUP BY g.name, g.sort_order ORDER BY g.sort_order NULLS LAST",
    )
    .fetch_all(&pool)
    .await?;
    let counts: Vec<i64> = in_use.into_iter().map(|(_, count)| count).collect();
    assert_eq!(counts, [4, 2, 12, 10]);
    Ok(())
}

#[sqlx::test(migrations = false)]
async fn names_are_compared_as_the_report_card_compares_them(pool: PgPool) -> TestResult {
    migrate_to_six(&pool).await?;
    sqlx::query("INSERT INTO subjects (name) VALUES (' FIQIH '), ('Seni dan Budaya'), ('Ushul')")
        .execute(&pool)
        .await?;
    let kept: Uuid = sqlx::query_scalar(
        "WITH grade AS (INSERT INTO grades (level, name) VALUES (7, 'VII') RETURNING id)
         INSERT INTO grade_subject_layouts (grade_id, subject_id, parent_label, sort_order)
         SELECT grade.id, subjects.id, 'Asy-Syari''ah', 1
         FROM grade, subjects WHERE subjects.name = 'Ushul' RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    sqlx::raw_sql(ADDED).execute(&pool).await?;

    let expected = [
        (" FIQIH ", PAI),
        ("Seni dan Budaya", None),
        ("Ushul", BOARDING),
    ]
    .map(|(name, group)| (name.to_owned(), group.map(str::to_owned)));
    assert_eq!(places(&pool).await?, expected);
    let label: Option<String> =
        sqlx::query_scalar("SELECT parent_label FROM grade_subject_layouts WHERE id = $1")
            .bind(kept)
            .fetch_one(&pool)
            .await?;
    assert_eq!(label.as_deref(), Some("Asy-Syari'ah"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_new_school_starts_without_groups(pool: PgPool) -> TestResult {
    let groups: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM subject_groups")
        .fetch_one(&pool)
        .await?;
    assert_eq!(groups, 0);
    Ok(())
}
