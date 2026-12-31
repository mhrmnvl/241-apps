use axum::http::{Method, StatusCode};
use sqlx::PgPool;

use super::{TestResult, build_harness, send_json, send_raw};

const STATIC_PAGES: [(&str, &str); 20] = [
    ("/", "MTs Persis 241 Al-Ikhlash"),
    ("/news", "MTs Persis 241 Al-Ikhlash"),
    ("/articles", "MTs Persis 241 Al-Ikhlash"),
    ("/announcements", "MTs Persis 241 Al-Ikhlash"),
    ("/agenda", "MTs Persis 241 Al-Ikhlash"),
    ("/gallery", "MTs Persis 241 Al-Ikhlash"),
    ("/about", "Profil"),
    ("/students", "Siswa"),
    ("/services", "Layanan"),
    ("/activities", "Kegiatan"),
    ("/admission", "Info PPDB"),
    ("/prayer-times", "Jadwal salat"),
    ("/explore", "Ruang jelajah"),
    ("/explore/daily", "Untuk setiap hari"),
    ("/explore/learn", "Meja belajar"),
    ("/explore/games", "Main sebentar"),
    ("/explore/read", "Baca pelan-pelan"),
    ("/explore/class", "Bareng di kelas"),
    ("/explore/make", "Buat, lalu simpan"),
    ("/explore/play", "Pojok bermain"),
];

#[sqlx::test(migrations = "./migrations")]
async fn static_pages_have_metadata_and_a_preview_title(pool: PgPool) -> TestResult {
    let (app, _) = build_harness(pool)?;
    for (path, title) in STATIC_PAGES {
        let uri = if path == "/" {
            "/portal/public/meta".to_owned()
        } else {
            format!("/portal/public/meta?path={path}")
        };
        let (status, _, body) = send_json(&app, Method::GET, &uri, None, None).await?;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(body["data"]["title"], title);
        assert_eq!(body["data"]["type"], "website");
        assert!(body["data"]["imageUrl"].is_null());
        assert!(body["data"]["publishedAt"].is_null());
        assert_eq!(
            body["data"]["canonicalUrl"],
            format!("https://mts241alikhlash.sch.id{path}")
        );

        let (status, _, raw) = send_raw(&app, Method::GET, path, None, None).await?;
        assert_eq!(status, StatusCode::OK, "{path}");
        let html = String::from_utf8(raw)?;
        assert!(html.contains(&format!("<title>{title}</title>")), "{path}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn sitemap_lists_every_static_page_once(pool: PgPool) -> TestResult {
    let (app, _) = build_harness(pool)?;
    let (status, _, body) =
        send_json(&app, Method::GET, "/portal/public/sitemap", None, None).await?;
    assert_eq!(status, StatusCode::OK);
    let entries = body["data"].as_array().ok_or("missing sitemap array")?;
    let paths: Vec<&str> = entries.iter().filter_map(|e| e["path"].as_str()).collect();
    assert_eq!(paths, STATIC_PAGES.map(|(path, _)| path));
    Ok(())
}
