pub(in crate::modules::letters) mod attachment_cmds;
pub(in crate::modules::letters) mod attachments;
pub(in crate::modules::letters) mod commands;
pub(in crate::modules::letters) mod counters;
pub(in crate::modules::letters) mod draft_updates;
pub(in crate::modules::letters) mod issue;
pub(in crate::modules::letters) mod issue_signers;
pub(in crate::modules::letters) mod letter_types;
pub(in crate::modules::letters) mod lifecycle_cmds;
pub(in crate::modules::letters) mod queries;
pub(in crate::modules::letters) mod references;
pub(in crate::modules::letters) mod relations;
pub(in crate::modules::letters) mod settings;
pub(in crate::modules::letters) mod signer_cmds;
pub(in crate::modules::letters) mod signers;
pub(in crate::modules::letters) mod subjects;
pub(in crate::modules::letters) mod types;

pub(in crate::modules::letters) use letter_types::{LetterRecord, LetterRecordRow};
pub(in crate::modules::letters) use types::{
    LetterAttachmentRecord, LetterCounterRecord, LetterSettingsRecord, LetterSignerRecord,
    LetterSubjectRecord, LinkedLetterActivityRecord, LinkedLetterCaseRecord,
    LinkedLetterIncidentRecord, NewLetter, NewLetterSubject,
};
