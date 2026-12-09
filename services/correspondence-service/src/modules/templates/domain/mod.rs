mod inputs;
mod models;
mod validation;

pub(crate) use inputs::ValidatedCreateTemplate;
pub use inputs::{CreateTemplateInput, UpdateTemplateInput};
pub use models::{LetterTemplate, ListTemplatesFilter, build_duplicate_name};
