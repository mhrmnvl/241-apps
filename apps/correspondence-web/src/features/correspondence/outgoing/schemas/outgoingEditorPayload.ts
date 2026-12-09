import {
  decreeSectionsObjectSchema,
  sanitizeDecreeSections,
} from '@/features/correspondence/templates/schemas/templatesSchemas'
import type { DecreeSections } from '@/features/correspondence/templates/types'
import type {
  CreateOutgoingLetterPayload,
  OutgoingEditorForm,
  OutgoingLetterMode,
  UpdateOutgoingLetterPayload,
} from '../types'
import { tryFormatHijriDate } from '../utils/hijriDate'

export type EditorValidationResult =
  { ok: true; decree: DecreeSections | null } | { ok: false; error: string }

export function validateEditorForm(
  form: OutgoingEditorForm,
  issueAfterSave: boolean,
): EditorValidationResult {
  if (!form.categoryId) {
    return { ok: false, error: 'Kategori surat wajib dipilih.' }
  }
  if (!form.city.trim()) {
    return { ok: false, error: 'Kota surat wajib diisi.' }
  }
  if (!form.subject.trim()) {
    return { ok: false, error: 'Perihal surat wajib diisi.' }
  }
  let decree: DecreeSections | null = null
  if (form.layoutType === 'DECREE') {
    const cleaned = sanitizeDecreeSections(form.decreeSections)
    const parsed = decreeSectionsObjectSchema.safeParse(cleaned)
    if (!parsed.success) {
      return {
        ok: false,
        error: parsed.error.issues[0]?.message ?? 'Struktur SK belum lengkap.',
      }
    }
    decree = parsed.data
  }
  if (issueAfterSave && form.mode === 'COMPOSED' && !form.signerId) {
    return {
      ok: false,
      error: 'Penandatangan wajib dipilih sebelum menerbitkan surat.',
    }
  }
  return { ok: true, decree }
}

function buildSharedBodyFields(
  form: OutgoingEditorForm,
  decree: DecreeSections | null,
) {
  const isFormal = form.layoutType === 'FORMAL_LETTER'
  return {
    templateId: form.templateId === 'NONE' ? null : form.templateId,
    layoutType: form.layoutType,
    letterDate: form.letterDate,
    city: form.city.trim(),
    subject: form.subject.trim(),
    recipientSummary: form.recipientSummary.trim() || null,
    attachmentLabel: form.attachmentLabel.trim() || '-',
    showRecipientBlock: isFormal ? form.showRecipientBlock : false,
    recipientHtml:
      isFormal && form.showRecipientBlock ? form.recipientHtml || null : null,
    showBasmalah: form.showBasmalah,
    showHijriDate: form.showHijriDate,
    showClosingMotto: form.showClosingMotto,
    bodyHtml: isFormal ? form.bodyHtml : '<p></p>',
    decreeSections: decree,
    hasAppendix: form.hasAppendix,
    appendixTitle: form.hasAppendix ? form.appendixTitle.trim() || null : null,
    appendixHtml: form.hasAppendix ? form.appendixHtml || null : null,
    signerId: form.signerId,
    subjectEntityType: form.subjectEntityType,
    subjectEntityId: form.subjectEntityId,
    notes: form.notes.trim() || null,
  }
}

export function buildCreateOutgoingPayload(
  form: OutgoingEditorForm,
  decree: DecreeSections | null,
  canSignDigital: boolean,
  issueImmediately: boolean,
): CreateOutgoingLetterPayload {
  return {
    categoryId: form.categoryId,
    mode: form.mode,
    hijriDateText: form.hijriDateText.trim() || null,
    useDigitalSignature: canSignDigital ? form.useDigitalSignature : false,
    useDigitalStamp: canSignDigital ? form.useDigitalStamp : false,
    issueImmediately,
    ...buildSharedBodyFields(form, decree),
  }
}

export function buildUpdateOutgoingPayload(
  form: OutgoingEditorForm,
  decree: DecreeSections | null,
  canSignDigital: boolean,
  isCategoryLocked: boolean,
  resolvedMode: OutgoingLetterMode,
): UpdateOutgoingLetterPayload {
  return {
    ...(isCategoryLocked ? {} : { categoryId: form.categoryId }),
    mode: resolvedMode,
    hijriDateText: form.hijriCustomized
      ? form.hijriDateText.trim() || null
      : tryFormatHijriDate(form.letterDate) || null,
    ...(canSignDigital
      ? {
          useDigitalSignature: form.useDigitalSignature,
          useDigitalStamp: form.useDigitalStamp,
        }
      : {}),
    ...buildSharedBodyFields(form, decree),
  }
}
