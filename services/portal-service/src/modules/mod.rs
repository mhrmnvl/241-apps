pub mod agenda;
pub mod files;
pub mod gallery;
pub(crate) mod homepage;
pub mod media;
pub mod pages;
pub mod posts;
pub(crate) mod prayer_calendar;
pub mod school_profile;
pub(crate) mod taxonomy;

use utoipa::OpenApi;

pub fn merge_openapi(doc: &mut utoipa::openapi::OpenApi) {
    doc.merge(files::FilesApi::openapi());
    doc.merge(media::MediaApi::openapi());
    doc.merge(posts::PostsApi::openapi());
    doc.merge(taxonomy::TaxonomyApi::openapi());
    doc.merge(gallery::GalleryApi::openapi());
    doc.merge(agenda::AgendaApi::openapi());
    doc.merge(pages::PagesApi::openapi());
    doc.merge(school_profile::SchoolProfileApi::openapi());
    doc.merge(prayer_calendar::PrayerCalendarApi::openapi());
    doc.merge(homepage::HomepageApi::openapi());
}
