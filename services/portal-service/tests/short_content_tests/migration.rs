use sqlx::PgPool;
use uuid::Uuid;

use crate::harness::TestResult;

#[sqlx::test(migrations = false)]
async fn the_new_tables_come_beside_the_content_that_is_there(pool: PgPool) -> TestResult {
    let migrator = sqlx::migrate!("./migrations");
    migrator.run_to(5, &pool).await?;
    let file = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO files (id, filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ($1, 'a.png', 'a.png', 'image/png', 1, 'portal/files/a.png')",
    )
    .bind(file)
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO portal_agenda_entries (title, slug, description, start_time, end_time, location, author_id)
         VALUES ('Rapat', 'rapat', 'Rapat', now(), now() + interval '1 hour', 'Aula', $1)",
    )
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await?;

    migrator.run(&pool).await?;

    let kept: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM files), (SELECT COUNT(*) FROM portal_agenda_entries)",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(kept, (1, 1));
    let add_work = "INSERT INTO portal_works (kind, title, body, image_file_id, image_alt_text, student_name, class_name, created_by_id)
         VALUES ($1, 'Judul', $2, $3, $4, 'Rafi', 'VII', gen_random_uuid())";
    for (kind, body, image, alt, allowed) in [
        ("POEM", Some("Puisi"), None, None, true),
        ("DRAWING", None, Some(file), Some("Gambar"), true),
        ("NOVEL", Some("Puisi"), None, None, false),
        ("POEM", None, None, None, false),
        ("DRAWING", None, Some(file), None, false),
        ("POEM", Some("Puisi"), None, Some("Gambar"), false),
    ] {
        let added = sqlx::query(add_work)
            .bind(kind)
            .bind(body)
            .bind(image)
            .bind(alt)
            .execute(&pool)
            .await;
        assert_eq!(added.is_ok(), allowed, "{kind} {body:?} {alt:?}");
    }
    let add_message = "INSERT INTO portal_employee_messages (employee_id, message, created_by_id)
         VALUES ($1, $2, gen_random_uuid())";
    for (message, allowed) in [("Halo", true), ("Lagi", false)] {
        let added = sqlx::query(add_message)
            .bind(file)
            .bind(message)
            .execute(&pool)
            .await;
        assert_eq!(added.is_ok(), allowed, "{message}");
    }
    Ok(())
}
