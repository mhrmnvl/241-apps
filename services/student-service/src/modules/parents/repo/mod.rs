mod commands;
mod queries;

use chrono::NaiveDate;
use uuid::Uuid;

pub(crate) use commands::{create, soft_delete, update};
pub(crate) use queries::{
    count_by_occupation, exists_by_nik, find_by_id, list, list_student_links,
};

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ParentRow {
    pub id: Uuid,
    pub name: String,
    pub nik: String,
    pub birth_place: String,
    pub birth_date: NaiveDate,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub occupation_id: Uuid,
    pub education_id: Option<Uuid>,
    pub income: Option<String>,
    pub student_parents_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ParentStudentRow {
    pub student_id: Uuid,
    pub is_primary: bool,
}
