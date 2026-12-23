use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

pub async fn create_role(
    pool: &PgPool,
    name: &str,
    code: &str,
    description: Option<&str>,
    permission_ids: Option<&[Uuid]>,
) -> Result<Uuid, AppError> {
    let mut tx = pool.begin().await?;
    let inserted: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO roles (name, code, description, is_system)
         VALUES ($1, $2, $3, false)
         RETURNING id",
    )
    .bind(name)
    .bind(code)
    .bind(description)
    .fetch_one(&mut *tx)
    .await;

    let role_id = match inserted {
        Ok(id) => id,
        Err(err) if is_unique(&err) => {
            return Err(AppError::conflict(
                "ROLE_CODE_EXISTS",
                "Kode role sudah digunakan",
            ));
        }
        Err(err) => return Err(err.into()),
    };

    if let Some(ids) = permission_ids {
        insert_role_permissions(&mut tx, role_id, ids).await?;
    }
    tx.commit().await?;
    Ok(role_id)
}

pub async fn update_role(
    pool: &PgPool,
    id: Uuid,
    name: Option<&str>,
    description: &PatchField<String>,
    permission_ids: Option<&[Uuid]>,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let (set_desc, desc_val) = match description {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(v) => (true, Some(v.as_str())),
    };
    sqlx::query(
        "UPDATE roles
         SET name = COALESCE($2, name),
             description = CASE WHEN $3 THEN $4 ELSE description END,
             updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(name)
    .bind(set_desc)
    .bind(desc_val)
    .execute(&mut *tx)
    .await?;

    if let Some(ids) = permission_ids {
        sqlx::query("DELETE FROM role_permissions WHERE role_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        insert_role_permissions(&mut tx, id, ids).await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn delete_role(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    sqlx::query("DELETE FROM roles WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn assign_role(pool: &PgPool, role_id: Uuid, user_id: Uuid) -> Result<(), AppError> {
    let res = sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2)")
        .bind(user_id)
        .bind(role_id)
        .execute(pool)
        .await;
    match res {
        Ok(_) => Ok(()),
        Err(err) if is_unique(&err) => Err(AppError::conflict(
            "ROLE_ALREADY_ASSIGNED",
            "Pengguna sudah memiliki role tersebut",
        )),
        Err(err) => Err(err.into()),
    }
}

pub async fn unassign_role(pool: &PgPool, role_id: Uuid, user_id: Uuid) -> Result<bool, AppError> {
    let affected = sqlx::query("DELETE FROM user_roles WHERE user_id = $1 AND role_id = $2")
        .bind(user_id)
        .bind(role_id)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(affected > 0)
}

async fn insert_role_permissions(
    tx: &mut Transaction<'_, Postgres>,
    role_id: Uuid,
    permission_ids: &[Uuid],
) -> Result<(), AppError> {
    if permission_ids.is_empty() {
        return Ok(());
    }
    let res = sqlx::query(
        "INSERT INTO role_permissions (role_id, permission_id)
         SELECT $1, pid FROM UNNEST($2::uuid[]) AS pid
         ON CONFLICT DO NOTHING",
    )
    .bind(role_id)
    .bind(permission_ids)
    .execute(&mut **tx)
    .await;
    match res {
        Ok(_) => Ok(()),
        Err(err) if is_fk_violation(&err) => Err(AppError::bad_request(
            "Ada permission yang tidak ditemukan. Muat ulang halaman.",
        )),
        Err(err) => Err(err.into()),
    }
}

fn is_unique(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505")
    )
}

fn is_fk_violation(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23503")
    )
}
