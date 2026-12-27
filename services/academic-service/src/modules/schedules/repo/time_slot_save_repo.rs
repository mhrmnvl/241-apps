use jiff_sqlx::ToSqlx;
use service_kit::error::AppError;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::modules::schedules::domain::time_slots::ValidatedCreateTimeSlot;

const PARKED_ORDER: i32 = 1_000_000_000;

pub(crate) async fn park_orders(conn: &mut PgConnection, ids: &[Uuid]) -> Result<u64, AppError> {
    let parked = sqlx::query(
        "UPDATE time_slots ts SET \"order\" = $2 + asked.position::int
         FROM UNNEST($1::uuid[]) WITH ORDINALITY AS asked (id, position)
         WHERE ts.id = asked.id AND ts.deleted_at IS NULL",
    )
    .bind(ids)
    .bind(PARKED_ORDER)
    .execute(conn)
    .await?;
    Ok(parked.rows_affected())
}

pub(crate) async fn all_types_exist(
    conn: &mut PgConnection,
    type_ids: &[Uuid],
) -> Result<bool, AppError> {
    let missing: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM UNNEST($1::uuid[]) AS asked (id)
            WHERE NOT EXISTS (
                SELECT 1 FROM time_slot_types t WHERE t.id = asked.id AND t.deleted_at IS NULL
            )
        )",
    )
    .bind(type_ids)
    .fetch_one(conn)
    .await?;
    Ok(!missing)
}

pub(crate) async fn any_order_taken(
    conn: &mut PgConnection,
    slots: &[ValidatedCreateTimeSlot],
) -> Result<bool, AppError> {
    let type_ids: Vec<Uuid> = slots.iter().map(|slot| slot.type_id).collect();
    let orders: Vec<i32> = slots.iter().map(|slot| slot.order).collect();
    let taken: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM time_slots ts
            JOIN UNNEST($1::uuid[], $2::int[]) AS asked (type_id, position)
              ON asked.type_id = ts.type_id AND asked.position = ts.\"order\"
            WHERE ts.deleted_at IS NULL
        )",
    )
    .bind(&type_ids)
    .bind(&orders)
    .fetch_one(conn)
    .await?;
    Ok(taken)
}

pub(crate) async fn write(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    slot: &ValidatedCreateTimeSlot,
) -> Result<(), AppError> {
    let sql = if id.is_some() {
        "UPDATE time_slots
         SET name = $2, start_time = $3, end_time = $4, \"order\" = $5, type_id = $6
         WHERE id = $1"
    } else {
        "INSERT INTO time_slots (id, name, start_time, end_time, \"order\", type_id)
         VALUES (COALESCE($1, gen_random_uuid()), $2, $3, $4, $5, $6)"
    };
    sqlx::query(sql)
        .bind(id)
        .bind(&slot.name)
        .bind(slot.start_time.to_sqlx())
        .bind(slot.end_time.to_sqlx())
        .bind(slot.order)
        .bind(slot.type_id)
        .execute(conn)
        .await?;
    Ok(())
}
