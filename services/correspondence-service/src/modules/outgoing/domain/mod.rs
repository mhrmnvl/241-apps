mod create_validation;
mod enums;
mod inputs;
mod models;
mod update_validation;
mod validated;
mod validation;

pub use crate::modules::outgoing::snapshot::{LetterheadSnapshot, SignerSnapshot};
pub use enums::{
    CreateOutgoingLetterMode, OutgoingLetterMode, OutgoingLetterSortBy, OutgoingLetterStatus,
    SnapshotAssetSlot,
};
pub use inputs::{
    CreateOutgoingLetterInput, ReserveOutgoingLetterInput, UpdateOutgoingLetterInput,
    VoidOutgoingLetterInput,
};
pub use models::{ListOutgoingLettersFilter, OutgoingLetter, resolve_letter_date};
pub(crate) use validated::{
    ArchiveFileMeta, NewOutgoingLetterRecord, ValidatedCreateOutgoing, ValidatedReserveOutgoing,
    ValidatedUpdateOutgoing,
};
pub(crate) use validation::{require_valid_decree_sections, validate_void_reason};
