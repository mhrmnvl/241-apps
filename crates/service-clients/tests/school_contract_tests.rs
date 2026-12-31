mod contract;

use std::collections::HashMap;

use contract::{Provider, TestResult, read_contract};
use serde_json::json;
use service_clients::academic::{AcademicClient, LessonScope, PassingScoreQuery};
use service_clients::student::{
    EnrollmentSearchQuery, StudentClient, StudentNis, StudentOptionsQuery,
};
use uuid::Uuid;

const ID: Uuid = Uuid::from_u128(7);
const OPTION_LISTS: [&str; 17] = [
    "occupations",
    "educations",
    "income-ranges",
    "financing-sources",
    "disability-types",
    "special-needs",
    "student-residences",
    "parent-residences",
    "transportations",
    "travel-distances",
    "travel-times",
    "parent-life-statuses",
    "domiciles",
    "scholarship-categories",
    "scholarship-provider-types",
    "competition-fields",
    "competition-levels",
];

macro_rules! check_all {
    ($provider:expr, $client:expr, $($call:ident($($arg:expr),* $(,)?)),+ $(,)?) => {
        $($provider.check(stringify!($call), &$client.$call($($arg),*).await);)+
        assert_eq!($provider.problems(), Vec::<String>::new());
    };
}

#[tokio::test]
async fn academic_answers_what_its_client_reads_about_reference_data() -> TestResult {
    let provider = Provider::start(read_contract("academic")?).await;
    let client = AcademicClient::new(Provider::client()?, provider.url());
    for list in OPTION_LISTS {
        provider.check(list, &client.active_options(list).await);
        provider.check(list, &client.options_by_ids(list, &[ID]).await);
    }
    check_all!(
        provider,
        client,
        active_academic_year(),
        active_academic_year_cached(),
        academic_year(ID),
        academic_years(),
        academic_years_by_ids(&[ID]),
        active_semester(),
        active_semester_cached(),
        semester(ID),
        semesters(),
        semesters_by_ids(&[ID]),
        semesters_of_year(ID),
        active_grades(),
        grades_by_ids(&[ID]),
        subjects_by_ids(&[ID]),
        occupation(ID),
        public_summary(),
        settings(),
        subject_places(&[ID]),
    );
    Ok(())
}

#[tokio::test]
async fn academic_answers_what_its_client_reads_about_classrooms() -> TestResult {
    let provider = Provider::start(read_contract("academic")?).await;
    let client = AcademicClient::new(Provider::client()?, provider.url());
    let score = PassingScoreQuery {
        grade_id: ID,
        academic_year_id: ID,
        subject_id: ID,
    };
    check_all!(
        provider,
        client,
        classrooms(Some(ID), Some(ID)),
        classrooms_of_year(ID),
        classrooms_of_year_cached(ID),
        classrooms_by_ids(&[ID]),
        classroom(ID),
        classroom_summary(ID),
        grade_levels_of_year(ID),
        homeroom_supervisor(ID, ID),
        supervises_classroom(ID, ID, ID),
        supervised_classrooms(ID, ID),
        passing_scores(&[score]),
        teaching_assignment_exists(ID, Some(ID)),
        teaching_assignments_by_ids(&[ID]),
        find_teaching_assignment(ID, ID, ID),
        teaching_assignments_of_employee(ID, ID),
        teaching_assignments_of_classroom(ID, ID),
        unscheduled_assignments(ID),
        remove_empty_assignment(ID, ID, ID, "1", false),
        teaching_load(ID, ID),
        teaching_employee_ids(ID),
        schedules_by_ids(&[ID]),
        lessons(LessonScope::Classroom(ID), "MONDAY"),
        lessons(LessonScope::Employee(ID), "MONDAY"),
        achievements(ID, &[ID]),
        extracurricular_rosters(ID),
    );
    Ok(())
}

#[tokio::test]
async fn a_classroom_context_leaves_out_only_repeated_details() -> TestResult {
    let provider = Provider::start(read_contract("academic")?).await;
    let client = AcademicClient::new(Provider::client()?, provider.url());
    let context = client.classroom_context(ID, Some(ID), Some(5)).await;
    provider.check("context", &context);
    let left_out = [
        "classroom.classroomSupervisors.classroom",
        "classroom.classroomSupervisors.semester",
        "structure.classroom.grade",
        "subjects.classroom.isActive",
        "supervisor.classroom.grade",
    ];
    assert_eq!(
        provider.problems(),
        left_out.map(|field| format!("context.{field}: not filled by the contract"))
    );
    Ok(())
}

#[tokio::test]
async fn student_answers_what_its_client_reads_about_students() -> TestResult {
    let provider = Provider::start(read_contract("student")?).await;
    let client = StudentClient::new(Provider::client()?, provider.url());
    let options = StudentOptionsQuery {
        search: Some("Budi".to_owned()),
        status: Some("ACTIVE".to_owned()),
        grade_id: Some(ID),
        classroom_id: Some(ID),
    };
    let page = client.options_page(&options, 1, 50).await?;
    provider.check("options_page", &Ok::<_, String>(page.data));
    check_all!(
        provider,
        client,
        by_user(ID),
        by_ids(&[ID]),
        by_user_ids(&[ID]),
        find_options(&options, Some(20)),
        all_options(&options),
        active_directory(),
        personal_data_by_ids(&[ID]),
        public_summary(),
        participant_number(ID, ID),
        participant_numbers(&[ID], ID),
        issue_participant_numbers(ID),
        count_parents_by_occupation(ID),
    );
    Ok(())
}

#[tokio::test]
async fn student_answers_what_its_client_reads_about_enrollments() -> TestResult {
    let provider = Provider::start(read_contract("student")?).await;
    let client = StudentClient::new(Provider::client()?, provider.url());
    let search = EnrollmentSearchQuery {
        student_id: Some(ID),
        classroom_id: Some(ID),
        semester_id: Some(ID),
        limit: Some(10),
    };
    let new_student = json!({
        "userId": ID, "nis": "1", "nisn": "2",
        "profile": {
            "name": "Budi", "nik": "3205000000000001", "gender": "MALE",
            "birthPlace": "Garut", "birthDate": "2013-01-02",
        },
    });
    let new_numbers = [StudentNis {
        student_id: ID,
        nis: "12".to_owned(),
    }];
    check_all!(
        provider,
        client,
        enroll(&new_student, "bearer"),
        enrollment(ID),
        active_enrollment(ID, Some(ID)),
        enrollments_of_classroom(ID, Some(ID), Some(500), true),
        enrollments_by_ids(&[ID]),
        search_enrollments(&search),
        count_active(&[ID]),
        count_by_classrooms(&[ID], ID),
        count_by_classroom(ID),
        count_by_semester(ID),
        count_by_semesters(&[ID]),
        rollover(ID, ID, &HashMap::from([(ID, ID)])),
        save_nis(&new_numbers, "bearer"),
    );
    assert_eq!(provider.problems(), Vec::<String>::new());
    Ok(())
}
