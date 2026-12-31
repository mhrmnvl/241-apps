use super::domain::DEFAULT_SITE_NAME;
use crate::shared::visibility::PostType;

pub(super) const STATIC_PAGES: [(&str, &str); 20] = [
    ("/", DEFAULT_SITE_NAME),
    ("/news", DEFAULT_SITE_NAME),
    ("/articles", DEFAULT_SITE_NAME),
    ("/announcements", DEFAULT_SITE_NAME),
    ("/agenda", DEFAULT_SITE_NAME),
    ("/gallery", DEFAULT_SITE_NAME),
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

pub(super) fn static_page_title(path: &str) -> Option<&'static str> {
    STATIC_PAGES
        .iter()
        .find(|(page, _)| *page == path)
        .map(|(_, title)| *title)
}

pub(super) fn post_section(post_type: PostType) -> &'static str {
    match post_type {
        PostType::News => "news",
        PostType::Article => "articles",
        PostType::Announcement => "announcements",
    }
}

pub(super) fn post_type_of_section(section: &str) -> Option<PostType> {
    [PostType::News, PostType::Article, PostType::Announcement]
        .into_iter()
        .find(|post_type| post_section(*post_type) == section)
}
