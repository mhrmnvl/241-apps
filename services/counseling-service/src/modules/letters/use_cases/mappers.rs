use std::collections::HashMap;

use uuid::Uuid;

use crate::modules::attachments::{AttachmentRecord, AttachmentSummaryDto};
use crate::modules::letters::repo::{
    LetterAttachmentRecord, LetterCounterRecord, LetterRecord, LetterSettingsRecord,
    LetterSignerRecord, LetterSubjectRecord,
};
use crate::modules::letters::use_cases::dto::{
    LetterAttachmentDto, LetterSubjectDto, LetterSummaryDto,
};
use crate::modules::letters::use_cases::settings_dto::{
    LetterCounterDto, LetterSettingsDto, LetterSignerDto,
};
use crate::platform::profile_lookup::SchoolProfileRef;

pub(super) fn map_settings_dto(
    s: LetterSettingsRecord,
    school: SchoolProfileRef,
    att_map: &HashMap<Uuid, AttachmentRecord>,
) -> LetterSettingsDto {
    let logo_attachment = s
        .logo_attachment_id
        .and_then(|id| att_map.get(&id).cloned())
        .map(AttachmentSummaryDto::from);
    let stamp_attachment = s
        .stamp_attachment_id
        .and_then(|id| att_map.get(&id).cloned())
        .map(AttachmentSummaryDto::from);
    LetterSettingsDto {
        id: s.id,
        institution_code: s.institution_code,
        academic_year_code: s.academic_year_code,
        number_pattern: s.number_pattern,
        default_city: s.default_city,
        arabic_institution_name: s.arabic_institution_name,
        institution_title: s.institution_title,
        address_lines: school.address.unwrap_or_default(),
        phone: school.phone,
        email: school.email,
        accreditation_bar: s.accreditation_bar,
        closing_motto_arabic: s.closing_motto_arabic,
        logo_attachment_id: s.logo_attachment_id,
        stamp_attachment_id: s.stamp_attachment_id,
        logo_attachment,
        stamp_attachment,
        updated_by_user_id: s.updated_by_user_id,
        updated_at: s.updated_at.to_jiff(),
    }
}

pub(super) fn map_signer_dto(
    s: LetterSignerRecord,
    att_map: &HashMap<Uuid, AttachmentRecord>,
) -> LetterSignerDto {
    let signature_attachment = s
        .signature_attachment_id
        .and_then(|id| att_map.get(&id).cloned())
        .map(AttachmentSummaryDto::from);
    LetterSignerDto {
        id: s.id,
        employee_id: s.employee_id,
        user_id: s.user_id,
        name: s.name,
        title: s.title,
        nip: s.nip,
        role_slot: s.role_slot,
        signature_attachment_id: s.signature_attachment_id,
        signature_attachment,
        is_default: s.is_default,
        is_active: s.is_active,
        created_at: s.created_at.to_jiff(),
        updated_at: s.updated_at.to_jiff(),
    }
}

impl From<LetterCounterRecord> for LetterCounterDto {
    fn from(c: LetterCounterRecord) -> Self {
        Self {
            letter_type: c.letter_type,
            code: c.letter_type.default_code().to_owned(),
            scope: c.letter_type.counter_scope().to_owned(),
            year: c.year,
            last_number: c.last_number,
            max_issued_sequence: c.max_issued_sequence,
        }
    }
}

impl From<LetterSubjectRecord> for LetterSubjectDto {
    fn from(s: LetterSubjectRecord) -> Self {
        Self {
            id: s.id,
            student_id: s.student_id,
            student_user_id: s.student_user_id,
            student_nis: s.student_nis_snapshot,
            name: s.name_snapshot,
            class_or_role: s.class_or_role_snapshot,
            institution: s.institution_snapshot,
            sort_order: s.sort_order,
        }
    }
}

impl From<LetterAttachmentRecord> for LetterAttachmentDto {
    fn from(a: LetterAttachmentRecord) -> Self {
        Self {
            id: a.id,
            letter_id: a.letter_id,
            source_incident_evidence_id: a.source_incident_evidence_id,
            label: a.label,
            include_in_print: a.include_in_print,
            sort_order: a.sort_order,
            created_at: a.created_at,
            attachment: AttachmentSummaryDto::from(a.attachment),
        }
    }
}

pub(super) fn map_letter_summary(
    r: LetterRecord,
    names: &HashMap<Uuid, String>,
) -> LetterSummaryDto {
    let created_by_name = names.get(&r.created_by_user_id).cloned();
    LetterSummaryDto {
        id: r.id,
        letter_type: r.letter_type,
        warning_level: r.warning_level,
        status: r.status,
        semester_id: r.semester_id,
        academic_year_label: r.academic_year_label,
        letter_year: r.letter_year,
        sequence_number: r.sequence_number,
        letter_number: r.letter_number,
        letter_date: r.letter_date,
        city: r.city,
        subject: r.subject,
        attachment_label: r.attachment_label,
        subject_kind: r.subject_kind,
        student_id: r.student_id,
        student_user_id: r.student_user_id,
        student_nis: r.student_nis_snapshot,
        student_name: r.student_name_snapshot,
        classroom_name: r.classroom_name_snapshot,
        recipient_name: r.recipient_name,
        subject_count: r.subject_count,
        attachment_count: r.attachment_count,
        has_signed_archive: r.signed_archive_attachment_id.is_some(),
        incident_id: r.incident_id,
        case_id: r.case_id,
        activity_id: r.activity_id,
        issued_at: r.issued_at,
        voided_at: r.voided_at,
        created_by_user_id: r.created_by_user_id,
        created_by_name,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}
