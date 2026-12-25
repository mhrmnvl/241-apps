use serde_json::{Value, json};
use uuid::Uuid;

pub(crate) fn teaching_assignment(subject_id: Uuid, classroom_id: Uuid, grade_id: Uuid) -> Value {
    json!({
        "id": Uuid::new_v4(),
        "employeeId": Uuid::new_v4(),
        "classroomId": classroom_id,
        "subjectId": subject_id,
        "semesterId": Uuid::new_v4(),
        "subjectName": "Matematika",
        "classroomCode": "7A",
        "classroomGradeId": grade_id,
        "classroomAcademicYearId": Uuid::new_v4()
    })
}
