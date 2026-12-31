use std::collections::{BTreeMap, HashMap};

use sqlx::{Postgres, Transaction};
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
pub(super) struct SyncPlanCounts {
    pub created: usize,
    pub reassigned: usize,
    pub retired: usize,
}

#[derive(sqlx::FromRow)]
struct ExistingAssignmentRow {
    id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    employee_id: Uuid,
}

async fn retire_assignment(
    tx: &mut Transaction<'_, Postgres>,
    assignment_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE schedules SET deleted_at = now()
         WHERE teaching_assignment_id = $1 AND deleted_at IS NULL",
    )
    .bind(assignment_id)
    .execute(&mut **tx)
    .await?;
    sqlx::query("UPDATE teaching_assignments SET deleted_at = now() WHERE id = $1")
        .bind(assignment_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn deduplicate_existing(
    tx: &mut Transaction<'_, Postgres>,
    existing: Vec<ExistingAssignmentRow>,
    plan: &BTreeMap<(Uuid, Uuid), Uuid>,
) -> Result<(HashMap<(Uuid, Uuid), ExistingAssignmentRow>, usize), sqlx::Error> {
    let mut by_pair: HashMap<(Uuid, Uuid), Vec<ExistingAssignmentRow>> = HashMap::new();
    for row in existing {
        by_pair
            .entry((row.classroom_id, row.subject_id))
            .or_default()
            .push(row);
    }

    let mut kept = HashMap::with_capacity(by_pair.len());
    let mut retired = 0usize;
    for (pair, mut rows) in by_pair {
        let owner = plan.get(&pair).copied();
        rows.sort_by(|a, b| {
            let a_match = usize::from(Some(a.employee_id) != owner);
            let b_match = usize::from(Some(b.employee_id) != owner);
            a_match.cmp(&b_match).then_with(|| a.id.cmp(&b.id))
        });
        let mut iter = rows.into_iter();
        if let Some(keep) = iter.next() {
            kept.insert(pair, keep);
        }
        for extra in iter {
            retire_assignment(tx, extra.id).await?;
            retired += 1;
        }
    }
    Ok((kept, retired))
}

async fn upsert_assignment(
    tx: &mut Transaction<'_, Postgres>,
    semester_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    employee_id: Uuid,
) -> Result<(), sqlx::Error> {
    let buried: Option<(Uuid, bool)> = sqlx::query_as(
        "SELECT id, removed_empty_at IS NULL FROM teaching_assignments
         WHERE classroom_id = $1 AND subject_id = $2 AND semester_id = $3
           AND deleted_at IS NOT NULL
         ORDER BY deleted_at DESC, id ASC LIMIT 1 FOR UPDATE",
    )
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_optional(&mut **tx)
    .await?;

    if let Some((id, true)) = buried {
        sqlx::query(
            "UPDATE teaching_assignments SET employee_id = $2, deleted_at = NULL WHERE id = $1",
        )
        .bind(id)
        .bind(employee_id)
        .execute(&mut **tx)
        .await?;
    } else {
        sqlx::query(
            "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(employee_id)
        .bind(classroom_id)
        .bind(subject_id)
        .bind(semester_id)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub(super) async fn sync_teaching_plan(
    tx: &mut Transaction<'_, Postgres>,
    semester_id: Uuid,
    classroom_ids: &[Uuid],
    plan: &BTreeMap<(Uuid, Uuid), Uuid>,
) -> Result<SyncPlanCounts, sqlx::Error> {
    let existing: Vec<ExistingAssignmentRow> = sqlx::query_as(
        "SELECT id, classroom_id, subject_id, employee_id
         FROM teaching_assignments
         WHERE deleted_at IS NULL AND semester_id = $1 AND classroom_id = ANY($2)
         ORDER BY id ASC FOR UPDATE",
    )
    .bind(semester_id)
    .bind(classroom_ids)
    .fetch_all(&mut **tx)
    .await?;

    let (kept, retired) = deduplicate_existing(tx, existing, plan).await?;
    let mut created = 0usize;
    let mut reassigned = 0usize;

    for (&(classroom_id, subject_id), &employee_id) in plan {
        if let Some(row) = kept.get(&(classroom_id, subject_id)) {
            if row.employee_id != employee_id {
                sqlx::query("UPDATE teaching_assignments SET employee_id = $2 WHERE id = $1")
                    .bind(row.id)
                    .bind(employee_id)
                    .execute(&mut **tx)
                    .await?;
                reassigned += 1;
            }
            continue;
        }
        upsert_assignment(tx, semester_id, classroom_id, subject_id, employee_id).await?;
        created += 1;
    }

    Ok(SyncPlanCounts {
        created,
        reassigned,
        retired,
    })
}
