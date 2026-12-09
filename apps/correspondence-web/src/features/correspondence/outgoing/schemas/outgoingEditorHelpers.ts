import type {
  CorrespondenceSetting,
  CorrespondenceSigner,
} from '@/features/correspondence/settings/types'
import { cloneDecreeSections } from '@/features/correspondence/templates/schemas/templatePayload'
import { createEmptyDecreeSections } from '@/features/correspondence/templates/schemas/templatesSchemas'
import type {
  LetterCategoryWithSequence,
  LetterTemplate,
} from '@/features/correspondence/templates/types'
import type {
  LookupContext,
  OutgoingEditorForm,
  OutgoingLetter,
} from '../types'
import { toDateInputValue, tryFormatHijriDate } from '../utils/hijriDate'
import {
  substituteHtmlPlaceholders,
  substituteTextPlaceholders,
} from '../utils/sanitizeLetterHtml'

export function createDefaultEditorForm(
  defaultCategory?: LetterCategoryWithSequence,
  defaultCity?: string,
  defaultSigner?: CorrespondenceSigner,
): OutgoingEditorForm {
  const defaultDate = toDateInputValue(null)
  return {
    categoryId: defaultCategory?.id ?? '',
    templateId: 'NONE',
    mode: 'COMPOSED',
    layoutType: defaultCategory?.defaultLayout ?? 'FORMAL_LETTER',
    letterDate: defaultDate,
    hijriDateText: tryFormatHijriDate(defaultDate),
    hijriCustomized: false,
    city: defaultCity || 'Bandung',
    subject: '',
    recipientSummary: '',
    attachmentLabel: '-',
    showRecipientBlock: true,
    recipientHtml: '<p>Kepada Yth.<br>di Tempat</p>',
    showBasmalah: false,
    showHijriDate: true,
    showClosingMotto: true,
    bodyHtml: '<p></p>',
    decreeSections: createEmptyDecreeSections(),
    hasAppendix: false,
    appendixTitle: '',
    appendixHtml: '<p></p>',
    signerId: defaultSigner?.id ?? null,
    useDigitalSignature: false,
    useDigitalStamp: false,
    subjectEntityType: null,
    subjectEntityId: null,
    notes: '',
  }
}

export function hydrateEditorForm(
  loaded: OutgoingLetter,
  signers: readonly CorrespondenceSigner[],
): OutgoingEditorForm {
  const loadedDate = toDateInputValue(loaded.letterDate)
  const syncedHijri = tryFormatHijriDate(loadedDate)
  const trimmedHijri = loaded.hijriDateText?.trim() ?? ''
  const defaultActiveSigner =
    loaded.status === 'DRAFT' || loaded.status === 'RESERVED'
      ? (signers.find((item) => item.isDefault && item.isActive)?.id ?? null)
      : null

  return {
    categoryId: loaded.categoryId,
    templateId: loaded.templateId ?? 'NONE',
    mode: loaded.mode === 'EXTERNAL_UPLOAD' ? 'EXTERNAL_UPLOAD' : 'COMPOSED',
    layoutType: loaded.layoutType,
    letterDate: loadedDate,
    hijriDateText: trimmedHijri || syncedHijri,
    hijriCustomized: Boolean(trimmedHijri && trimmedHijri !== syncedHijri),
    city: loaded.city,
    subject: loaded.subject,
    recipientSummary: loaded.recipientSummary ?? '',
    attachmentLabel: loaded.attachmentLabel || '-',
    showRecipientBlock: loaded.showRecipientBlock,
    recipientHtml: loaded.recipientHtml ?? '',
    showBasmalah: loaded.showBasmalah,
    showHijriDate: loaded.showHijriDate,
    showClosingMotto: loaded.showClosingMotto,
    bodyHtml: loaded.bodyHtml ?? '<p></p>',
    decreeSections: cloneDecreeSections(loaded.decreeSections),
    hasAppendix: loaded.hasAppendix,
    appendixTitle: loaded.appendixTitle ?? '',
    appendixHtml: loaded.appendixHtml ?? '<p></p>',
    signerId: loaded.signerId ?? defaultActiveSigner,
    useDigitalSignature: loaded.useDigitalSignature,
    useDigitalStamp: loaded.useDigitalStamp,
    subjectEntityType: loaded.subjectEntityType ?? null,
    subjectEntityId: loaded.subjectEntityId ?? null,
    notes: loaded.notes ?? '',
  }
}

export function buildGeneralPlaceholderMap(
  context: LookupContext | undefined,
  setting: CorrespondenceSetting | undefined,
  signer: CorrespondenceSigner | null,
): Record<string, string> {
  const map: Record<string, string> = {}
  if (context?.activeAcademicYearName) {
    map.tahun_ajaran = context.activeAcademicYearName
  }
  const schoolName = context?.schoolProfile?.name ?? setting?.institutionTitle
  if (schoolName) map.nama_sekolah = schoolName
  const schoolAddress = context?.schoolProfile?.address ?? setting?.addressLines
  if (schoolAddress) map.alamat_sekolah = schoolAddress
  if (signer) {
    map.nama_penandatangan = signer.name
    map.jabatan_penandatangan = signer.title
    map.nip_penandatangan = signer.nip ?? '-'
  }
  return map
}

export function applyPlaceholdersToEditorForm(
  form: OutgoingEditorForm,
  textValues: Record<string, string>,
  htmlValues: Record<string, string> = {},
): void {
  if (
    Object.keys(textValues).length === 0 &&
    Object.keys(htmlValues).length === 0
  ) {
    return
  }
  form.subject = substituteTextPlaceholders(form.subject, textValues)
  form.recipientHtml = substituteHtmlPlaceholders(
    form.recipientHtml,
    textValues,
    htmlValues,
  )
  form.bodyHtml = substituteHtmlPlaceholders(
    form.bodyHtml,
    textValues,
    htmlValues,
  )
  form.appendixTitle = substituteTextPlaceholders(
    form.appendixTitle,
    textValues,
  )
  form.appendixHtml = substituteHtmlPlaceholders(
    form.appendixHtml,
    textValues,
    htmlValues,
  )
  form.decreeSections = {
    headerTitle: substituteTextPlaceholders(
      form.decreeSections.headerTitle,
      textValues,
    ),
    aboutTitle: substituteTextPlaceholders(
      form.decreeSections.aboutTitle,
      textValues,
    ),
    considering: (form.decreeSections.considering ?? []).map((item) =>
      substituteTextPlaceholders(item, textValues),
    ),
    recalling: (form.decreeSections.recalling ?? []).map((item) =>
      substituteTextPlaceholders(item, textValues),
    ),
    noticing: (form.decreeSections.noticing ?? []).map((item) =>
      substituteTextPlaceholders(item, textValues),
    ),
    decisions: form.decreeSections.decisions.map((decision) => ({
      ordinal: substituteTextPlaceholders(decision.ordinal, textValues),
      content: substituteTextPlaceholders(decision.content, textValues),
    })),
    copies: (form.decreeSections.copies ?? []).map((item) =>
      substituteTextPlaceholders(item, textValues),
    ),
  }
}

export function applyTemplateToEditorForm(
  form: OutgoingEditorForm,
  tpl: LetterTemplate,
  isCategoryLocked: boolean,
): void {
  if (!isCategoryLocked) form.categoryId = tpl.categoryId
  form.layoutType = tpl.layoutType
  form.subject = tpl.defaultSubject
  form.attachmentLabel = tpl.defaultAttachmentLabel || '-'
  form.showRecipientBlock = tpl.showRecipientBlock
  form.recipientHtml = tpl.defaultRecipientHtml ?? ''
  form.showBasmalah = tpl.showBasmalah
  form.showHijriDate = tpl.showHijriDate
  form.showClosingMotto = tpl.showClosingMotto
  form.bodyHtml = tpl.bodyHtml || '<p></p>'
  form.decreeSections = cloneDecreeSections(tpl.decreeSections)
  form.hasAppendix = tpl.hasAppendix
  form.appendixTitle = tpl.appendixTitle ?? ''
  form.appendixHtml = tpl.appendixHtml ?? '<p></p>'
}
