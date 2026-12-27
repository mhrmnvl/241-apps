use std::collections::HashSet;

use service_kit::error::AppError;
use service_kit::ids::check_batch;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::students::domain::SaveNisRequest;
use crate::modules::students::domain::validation::{MAX_NIS_LEN, validate_required_text};
use crate::modules::students::repo::nis_commands;

fn nis_taken(nis: &str) -> AppError {
    AppError::conflict("STUDENT_NIS_EXISTS").with("nis", nis)
}

pub(crate) async fn execute(pool: &PgPool, input: SaveNisRequest) -> Result<Vec<Uuid>, AppError> {
    check_batch(input.students.len())?;
    let mut ids = Vec::with_capacity(input.students.len());
    let mut numbers = Vec::with_capacity(input.students.len());
    let mut seen = HashSet::with_capacity(input.students.len());
    for student in input.students {
        let nis = validate_required_text(&student.nis, MAX_NIS_LEN, "nis")?;
        if !seen.insert(nis.clone()) {
            return Err(nis_taken(&nis));
        }
        ids.push(student.student_id);
        numbers.push(nis);
    }
    let mut tx = pool.begin().await?;
    nis_commands::clear(&mut tx, &ids).await?;
    if let Some(taken) = nis_commands::find_taken(&mut tx, &numbers).await? {
        return Err(nis_taken(&taken));
    }
    let saved = nis_commands::save(&mut tx, &ids, &numbers).await?;
    tx.commit().await?;
    Ok(saved)
}
