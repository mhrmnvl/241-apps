import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { DecreeSections } from '../types'

function integerField(
  min: number,
  max: number,
  messages: { int: string; min: string; max: string },
) {
  return z
    .union([z.number(), z.string()])
    .transform((value) => {
      if (typeof value === 'number') return value
      const trimmed = value.trim()
      return trimmed === '' ? Number.NaN : Number(trimmed)
    })
    .pipe(
      z
        .number(messages.int)
        .int(messages.int)
        .min(min, messages.min)
        .max(max, messages.max),
    )
}

export const categoryFormZod = z.object({
  name: z
    .string()
    .trim()
    .min(1, 'Nama kategori wajib diisi')
    .max(100, 'Maksimal 100 karakter'),
  code: z
    .string()
    .trim()
    .min(1, 'Kode kategori wajib diisi')
    .max(30, 'Maksimal 30 karakter'),
  defaultLayout: z.enum(['FORMAL_LETTER', 'DECREE']),
  numberPattern: z.string().trim().max(120, 'Maksimal 120 karakter'),
  sequencePadding: integerField(1, 8, {
    int: 'Harus bilangan bulat',
    min: 'Minimal 1 digit',
    max: 'Maksimal 8 digit',
  }),
  description: z.string().trim().max(300, 'Maksimal 300 karakter'),
  sortOrder: integerField(0, 9999, {
    int: 'Harus bilangan bulat',
    min: 'Minimal 0',
    max: 'Maksimal 9999',
  }),
  isActive: z.boolean(),
})

export const sequenceOffsetZod = z.object({
  year: integerField(2000, 2100, {
    int: 'Tahun harus bilangan bulat',
    min: 'Tahun minimal 2000',
    max: 'Tahun maksimal 2100',
  }),
  lastNumber: integerField(0, 999999, {
    int: 'Nomor urut harus bilangan bulat',
    min: 'Nomor urut minimal 0',
    max: 'Nomor urut maksimal 999999',
  }),
})

export const decreeDecisionObjectSchema = z.object({
  ordinal: z
    .string()
    .trim()
    .min(1, 'Label diktum wajib diisi')
    .max(60, 'Maksimal 60 karakter'),
  content: z
    .string()
    .trim()
    .min(1, 'Isi diktum wajib diisi')
    .max(4000, 'Maksimal 4000 karakter'),
})

export const decreeSectionsObjectSchema = z.object({
  headerTitle: z
    .string()
    .trim()
    .min(1, 'Judul SK wajib diisi')
    .max(255, 'Maksimal 255 karakter'),
  aboutTitle: z
    .string()
    .trim()
    .min(1, 'Tentang SK wajib diisi')
    .max(500, 'Maksimal 500 karakter'),
  considering: z.array(z.string().trim().min(1).max(2000)).default([]),
  recalling: z.array(z.string().trim().min(1).max(2000)).default([]),
  noticing: z.array(z.string().trim().min(1).max(2000)).default([]),
  decisions: z
    .array(decreeDecisionObjectSchema)
    .min(1, 'Minimal 1 diktum keputusan wajib diisi'),
  copies: z.array(z.string().trim().min(1).max(300)).default([]),
})

export const templateFormZod = z.object({
  categoryId: z.uuid('Pilih kategori surat'),
  name: z
    .string()
    .trim()
    .min(1, 'Nama template wajib diisi')
    .max(150, 'Maksimal 150 karakter'),
  layoutType: z.enum(['FORMAL_LETTER', 'DECREE']),
  entitySource: z.enum(['NONE', 'STUDENT', 'EMPLOYEE', 'EMPLOYEES_MULTI']),
  defaultSubject: z
    .string()
    .trim()
    .min(1, 'Perihal default wajib diisi')
    .max(255, 'Maksimal 255 karakter'),
  defaultAttachmentLabel: z
    .string()
    .trim()
    .min(1, 'Label lampiran wajib diisi')
    .max(100, 'Maksimal 100 karakter'),
  showRecipientBlock: z.boolean(),
  showBasmalah: z.boolean(),
  showHijriDate: z.boolean(),
  showClosingMotto: z.boolean(),
  hasAppendix: z.boolean(),
  appendixTitle: z.string().trim().max(255, 'Maksimal 255 karakter'),
  isActive: z.boolean(),
})

export type CategoryFormValues = z.infer<typeof categoryFormZod>
export type SequenceOffsetValues = z.infer<typeof sequenceOffsetZod>
export type TemplateFormValues = z.infer<typeof templateFormZod>

export const categoryFormSchema = toTypedSchema(categoryFormZod)
export const sequenceOffsetSchema = toTypedSchema(sequenceOffsetZod)
export const templateFormSchema = toTypedSchema(templateFormZod)

export function createEmptyDecreeSections(): DecreeSections {
  return {
    headerTitle: 'SURAT KEPUTUSAN KEPALA MADRASAH',
    aboutTitle: '',
    considering: [''],
    recalling: [''],
    noticing: [],
    decisions: [{ ordinal: 'KESATU', content: '' }],
    copies: [],
  }
}

export function sanitizeDecreeSections(
  sections: DecreeSections,
): DecreeSections {
  return {
    headerTitle: sections.headerTitle.trim(),
    aboutTitle: sections.aboutTitle.trim(),
    considering: (sections.considering ?? [])
      .map((item) => item.trim())
      .filter((item) => item.length > 0),
    recalling: (sections.recalling ?? [])
      .map((item) => item.trim())
      .filter((item) => item.length > 0),
    noticing: (sections.noticing ?? [])
      .map((item) => item.trim())
      .filter((item) => item.length > 0),
    decisions: sections.decisions.map((decision) => ({
      ordinal: decision.ordinal.trim(),
      content: decision.content.trim(),
    })),
    copies: (sections.copies ?? [])
      .map((item) => item.trim())
      .filter((item) => item.length > 0),
  }
}
