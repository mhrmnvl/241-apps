mod commands;
mod queries;

use uuid::Uuid;

pub(crate) use commands::{create, find_or_insert_in_tx, insert_in_tx, soft_delete, update};
pub(crate) use queries::{
    count_by_occupation, exists_by_nik, find_by_id, list, list_student_links,
};

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ParentRow {
    pub id: Uuid,
    pub name: String,
    pub nik: String,
    pub birth_place: String,
    pub birth_date: jiff_sqlx::Date,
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
