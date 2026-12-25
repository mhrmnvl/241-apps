use assessment_service::clients::academic_lookup::SubjectSummary;
use uuid::Uuid;

use crate::helpers::{
    ReportWorld, make_assignment, make_classroom, make_enrollment, make_profile, register_semester,
};

pub(crate) struct OneStudent {
    pub world: ReportWorld,
    pub semester: Uuid,
    pub classroom: Uuid,
    pub assignment: Uuid,
    pub user: Uuid,
    pub enrollment: Uuid,
}

pub(crate) fn one_student() -> OneStudent {
    let mut world = ReportWorld::default();
    let [year, semester, grade, classroom, subject, assignment] = [(); 6].map(|()| Uuid::new_v4());
    let [student, user, enrollment] = [(); 3].map(|()| Uuid::new_v4());
    register_semester(&mut world, semester, year, "Ganjil", "2026/2027", true);
    world.classrooms.insert(
        classroom,
        make_classroom(classroom, "7A", "Kelas 7A", grade, 7, "Kelas 7"),
    );
    world.subjects.insert(
        subject,
        SubjectSummary {
            id: subject,
            code: None,
            name: "Matematika".to_owned(),
        },
    );
    world.teaching_assignments.insert(
        assignment,
        make_assignment(
            assignment,
            classroom,
            subject,
            semester,
            (grade, year),
            "Matematika",
            Some(75),
        ),
    );
    world.enrollments.insert(
        enrollment,
        make_enrollment(
            enrollment, student, classroom, semester, user, "Ahmad", "1001",
        ),
    );
    world.student_by_user.insert(user, student);
    world
        .profiles
        .insert(user, make_profile(user, "Ahmad", "MALE"));
    OneStudent {
        world,
        semester,
        classroom,
        assignment,
        user,
        enrollment,
    }
}
