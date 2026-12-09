import {
  type TemplateFormValues,
  createEmptyDecreeSections,
  decreeSectionsObjectSchema,
  sanitizeDecreeSections,
} from './templatesSchemas'
import type {
  CreateTemplatePayload,
  DecreeSections,
  LetterCategoryWithSequence,
  LetterTemplate,
} from '../types'

export function cloneDecreeSections(
  source?: DecreeSections | null,
): DecreeSections {
  if (!source) return createEmptyDecreeSections()
  return {
    headerTitle: source.headerTitle,
    aboutTitle: source.aboutTitle,
    considering: [...(source.considering ?? [])],
    recalling: [...(source.recalling ?? [])],
    noticing: [...(source.noticing ?? [])],
    decisions: source.decisions.map((item) => ({ ...item })),
    copies: [...(source.copies ?? [])],
  }
}

export function createTemplateFormValues(
  editing: LetterTemplate | null,
  defaultCategory?: LetterCategoryWithSequence,
): TemplateFormValues {
  return {
    categoryId: editing?.categoryId ?? defaultCategory?.id ?? '',
    name: editing?.name ?? '',
    layoutType:
      editing?.layoutType ?? defaultCategory?.defaultLayout ?? 'FORMAL_LETTER',
    entitySource: editing?.entitySource ?? 'NONE',
    defaultSubject: editing?.defaultSubject ?? '',
    defaultAttachmentLabel: editing?.defaultAttachmentLabel ?? '-',
    showRecipientBlock: editing?.showRecipientBlock ?? true,
    showBasmalah: editing?.showBasmalah ?? false,
    showHijriDate: editing?.showHijriDate ?? true,
    showClosingMotto: editing?.showClosingMotto ?? true,
    hasAppendix: editing?.hasAppendix ?? false,
    appendixTitle: editing?.appendixTitle ?? '',
    isActive: editing?.isActive ?? true,
  }
}

export interface TemplateEditorRichContent {
  bodyHtml: string
  defaultRecipientHtml: string
  appendixHtml: string
  decreeSections: DecreeSections
}

export function createTemplateRichContent(
  editing: LetterTemplate | null,
): TemplateEditorRichContent {
  return {
    bodyHtml: editing?.bodyHtml ?? '<p></p>',
    defaultRecipientHtml: editing?.defaultRecipientHtml ?? '',
    appendixHtml: editing?.appendixHtml ?? '',
    decreeSections: cloneDecreeSections(editing?.decreeSections),
  }
}

export type BuildTemplatePayloadResult =
  { ok: true; payload: CreateTemplatePayload } | { ok: false; error: string }

export function buildTemplatePayload(
  form: TemplateFormValues,
  content: TemplateEditorRichContent,
): BuildTemplatePayloadResult {
  let nextDecreeSections: DecreeSections | null = null
  if (form.layoutType === 'DECREE') {
    const cleaned = sanitizeDecreeSections(content.decreeSections)
    const parsed = decreeSectionsObjectSchema.safeParse(cleaned)
    if (!parsed.success) {
      return {
        ok: false,
        error: parsed.error.issues[0]?.message ?? 'Struktur SK belum lengkap.',
      }
    }
    nextDecreeSections = parsed.data
  }

  return {
    ok: true,
    payload: {
      categoryId: form.categoryId,
      name: form.name.trim(),
      layoutType: form.layoutType,
      entitySource: form.entitySource,
      defaultSubject: form.defaultSubject.trim(),
      defaultAttachmentLabel: form.defaultAttachmentLabel.trim() || '-',
      showRecipientBlock:
        form.layoutType === 'FORMAL_LETTER' ? form.showRecipientBlock : false,
      defaultRecipientHtml:
        form.layoutType === 'FORMAL_LETTER' && form.showRecipientBlock
          ? content.defaultRecipientHtml || null
          : null,
      showBasmalah: form.showBasmalah,
      showHijriDate: form.showHijriDate,
      showClosingMotto: form.showClosingMotto,
      bodyHtml:
        form.layoutType === 'FORMAL_LETTER' ? content.bodyHtml : '<p></p>',
      decreeSections: nextDecreeSections,
      hasAppendix: form.hasAppendix,
      appendixTitle: form.hasAppendix
        ? form.appendixTitle.trim() || null
        : null,
      appendixHtml: form.hasAppendix ? content.appendixHtml || null : null,
      isActive: form.isActive,
    },
  }
}
