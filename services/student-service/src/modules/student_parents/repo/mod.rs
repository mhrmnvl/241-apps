mod commands;
mod queries;

use chrono::NaiveDate;
use uuid::Uuid;

pub(crate) use commands::{create, soft_delete, update};
pub(crate) use queries::{find_by_id, list_all_matching, list_paginated};

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct StudentParentRow {
    pub id: Uuid,
    pub student_id: Uuid,
    pub parent_id: Uuid,
    pub relation: String,
    pub is_primary: bool,
    pub student_user_id: Uuid,
    pub student_nis: String,
    pub student_nisn: String,
    pub parent_name: String,
    pub parent_nik: String,
    pub parent_birth_place: String,
    pub parent_birth_date: NaiveDate,
    pub parent_email: Option<String>,
    pub parent_phone: Option<String>,
    pub parent_occupation_id: Uuid,
    pub parent_education_id: Option<Uuid>,
}

pub(super) const SELECT_LINK_ROW_SQL: &str = "SELECT sp.id, sp.student_id, sp.parent_id, \
    sp.relation, sp.is_primary, \
    s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn, \
    p.name AS parent_name, p.nik AS parent_nik, p.birth_place AS parent_birth_place, \
    p.birth_date AS parent_birth_date, p.email AS parent_email, p.phone AS parent_phone, \
    p.occupation_id AS parent_occupation_id, p.education_id AS parent_education_id \
    FROM student_parents sp \
    JOIN students s ON s.id = sp.student_id \
    JOIN parents p ON p.id = sp.parent_id \
    WHERE sp.deleted_at IS NULL \
      AND s.deleted_at IS NULL \
      AND p.deleted_at IS NULL";
