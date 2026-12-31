pub mod domain;
pub(crate) mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::LibraryState;

pub use dto::{
    CreateCopyInput, CreateTitleInput, ListTitlesFilter, PublicTitleDto, UpdateCopyInput,
    UpdateTitleInput,
};
pub use use_cases::manage_categories::{
    CreateCategoryInput, UpdateCategoryInput, create_category, delete_category, list_categories,
    update_category,
};
pub use use_cases::manage_copies::{
    create_copy, delete_copy, find_copy_by_code, list_copies_by_title, update_copy,
};
pub use use_cases::manage_titles::{
    PagedTitles, create_title, delete_title, get_title, list_titles, update_title,
};

pub(crate) fn router() -> Router<LibraryState> {
    http::router()
}
