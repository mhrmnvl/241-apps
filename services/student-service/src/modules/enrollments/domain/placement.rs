use serde::Serialize;
use uuid::Uuid;

use crate::platform::academic_lookup::ClassroomDetail;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[expect(
    clippy::struct_field_names,
    reason = "the names match the enrollment columns"
)]
pub(crate) struct Placement {
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(Debug, Clone)]
pub(crate) struct ClassSeats {
    pub code: String,
    pub capacity: i32,
}

impl From<ClassroomDetail> for ClassSeats {
    fn from(class: ClassroomDetail) -> Self {
        Self {
            code: class.code,
            capacity: class.capacity,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FullClass {
    pub classroom_id: Uuid,
    pub code: String,
    pub capacity: i32,
    pub enrolled: i64,
    pub incoming: i64,
    pub missing: i64,
}
