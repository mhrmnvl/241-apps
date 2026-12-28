use identity_service::catalog;
use identity_service::modules::sso::policy::can_open_app;
use sqlx::PgPool;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const MIGRATIONS: [&str; 3] = [
    include_str!("../migrations/0013_roles_read_what_their_pages_show.sql"),
    include_str!("../migrations/0014_exam_rooms_and_achievements_read_semesters.sql"),
    include_str!("../migrations/0015_teachers_release_devices.sql"),
];

const GRANTS: [(&str, &str); 26] = [
    ("ACADEMIC_ADMIN", "library-clearance.read"),
    ("ADMISSION_ADMIN", "academic-years.read"),
    ("CURRICULUM_STAFF", "employees.read"),
    ("EXAM_ADMIN", "classrooms.read"),
    ("EXAM_ADMIN", "enrollments.read"),
    ("EXAM_ADMIN", "semesters.read"),
    ("EXAM_ADMIN", "students.read"),
    ("EXAM_ADMIN", "subjects.read"),
    ("EXAM_SUPERVISOR", "semesters.read"),
    ("EXAM_TECHNICIAN", "semesters.read"),
    ("FINANCE_STAFF", "academic-years.read"),
    ("FINANCE_STAFF", "admission-waves.read"),
    ("HEAD_OF_ADMINISTRATION", "academic-years.read"),
    ("HEAD_OF_ADMINISTRATION", "admission-waves.read"),
    ("OPERATOR", "library-clearance.read"),
    ("STUDENT_AFFAIRS_STAFF", "academic-years.read"),
    ("STUDENT_AFFAIRS_STAFF", "semesters.read"),
    ("TEACHER", "exam-sessions.release"),
    ("TREASURER", "academic-years.read"),
    ("VICE_PRINCIPAL_CURRICULUM", "admission-document-types.read"),
    ("VICE_PRINCIPAL_CURRICULUM", "admission-waves.read"),
    ("VICE_PRINCIPAL_CURRICULUM", "employees.read"),
    ("VICE_PRINCIPAL_STUDENT_AFFAIRS", "academic-years.read"),
    ("VICE_PRINCIPAL_STUDENT_AFFAIRS", "library-clearance.read"),
    ("VICE_PRINCIPAL_STUDENT_AFFAIRS", "semesters.read"),
    ("VICE_PRINCIPAL_STUDENT_AFFAIRS", "subjects.read"),
];

async fn all_grants(pool: &PgPool) -> Result<Vec<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT r.code, p.code FROM role_permissions g
         JOIN permissions p ON p.id = g.permission_id
         JOIN roles r ON r.id = g.role_id
         ORDER BY r.code, p.code",
    )
    .fetch_all(pool)
    .await
}

#[test]
fn a_role_that_opens_a_page_reads_its_data() {
    let missing: Vec<_> = GRANTS
        .iter()
        .filter(|(code, permission)| {
            !catalog::default_roles()
                .iter()
                .any(|role| role.code == *code && role.grants.iter().any(|g| g == permission))
        })
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

fn opens(role_code: &str, app: &str) -> bool {
    let codes = [role_code.to_owned(), "EMPLOYEE".to_owned()];
    let permissions: Vec<String> = catalog::default_roles()
        .iter()
        .filter(|role| codes.contains(&role.code))
        .flat_map(|role| role.grants.iter().map(ToString::to_string))
        .collect();
    can_open_app(app, &codes, &permissions)
}

#[test]
fn reading_years_and_semesters_alone_opens_no_academic_app() {
    for (role, own_app) in [
        ("ADMISSION_ADMIN", "admission"),
        ("EXAM_SUPERVISOR", "exam"),
        ("EXAM_TECHNICIAN", "exam"),
        ("FINANCE_STAFF", "finance"),
        ("HEAD_OF_ADMINISTRATION", "correspondence"),
        ("TREASURER", "finance"),
    ] {
        assert!(opens(role, own_app), "{role} lost {own_app}");
        for app in ["academic", "assessment"] {
            assert!(!opens(role, app), "{role} opens {app}");
        }
    }
    for role in ["EXAM_ADMIN", "STUDENT_AFFAIRS_STAFF", "TEACHER"] {
        assert!(opens(role, "academic"), "{role} lost academic");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn existing_roles_get_exactly_these_permissions_once(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let expected = all_grants(&pool).await?;
    for (role, permission) in GRANTS {
        sqlx::query(
            "DELETE FROM role_permissions g USING roles r, permissions p
             WHERE r.id = g.role_id AND p.id = g.permission_id AND r.code = $1 AND p.code = $2",
        )
        .bind(role)
        .bind(permission)
        .execute(&pool)
        .await?;
    }
    assert_eq!(
        all_grants(&pool).await?.len() + GRANTS.len(),
        expected.len()
    );

    for migration in MIGRATIONS.iter().chain(&MIGRATIONS) {
        sqlx::raw_sql(*migration).execute(&pool).await?;
    }

    assert_eq!(all_grants(&pool).await?, expected);
    Ok(())
}
