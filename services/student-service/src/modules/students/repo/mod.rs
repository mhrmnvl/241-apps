pub(crate) mod commands;
pub(crate) mod enroll_commands;
pub(crate) mod identity_read;
pub(crate) mod nis_commands;
pub(crate) mod personal_data_read;
pub(crate) mod queries;
pub(crate) mod update_commands;

use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::students::domain::personal_data::RawPersonalDataParent;

pub(crate) const STUDENT_SELECT_COLS: &str = "id, user_id, nis, nisn, status, grade_id, \
    child_order, sibling_count, family_status, \
    previous_school_name, previous_school_npsn, previous_school_address, \
    admitted_at, admitted_grade_id";

#[derive(Debug, Clone, FromRow)]
pub(crate) struct StudentRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: String,
    pub status: String,
    pub grade_id: Option<Uuid>,
    pub child_order: Option<i32>,
    pub sibling_count: Option<i32>,
    pub family_status: Option<String>,
    pub previous_school_name: Option<String>,
    pub previous_school_npsn: Option<String>,
    pub previous_school_address: Option<String>,
    pub admitted_at: Option<jiff_sqlx::Date>,
    pub admitted_grade_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct StudentWithEnrollments {
    pub student: StudentRow,
    pub enrollment_classroom_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, FromRow)]
pub(crate) struct PersonalDataStudentRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub child_order: Option<i32>,
    pub family_status: Option<String>,
    pub previous_school_name: Option<String>,
    pub admitted_at: Option<jiff_sqlx::Date>,
    pub admitted_grade_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct PersonalDataWithParents {
    pub student: PersonalDataStudentRow,
    pub parents: Vec<RawPersonalDataParent>,
}
