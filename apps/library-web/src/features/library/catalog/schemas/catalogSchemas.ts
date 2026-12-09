import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type {
  CreateTitleInput,
  UpdateCopyInput,
  UpdateTitleInput,
} from '../types'

const categoryZod = z.object({
  code: z
    .string()
    .trim()
    .min(1, 'Kode kategori wajib diisi')
    .max(32, 'Kode kategori maksimal 32 karakter'),
  name: z
    .string()
    .trim()
    .min(1, 'Nama kategori wajib diisi')
    .max(120, 'Nama kategori maksimal 120 karakter'),
})

export const categoryFormSchema = toTypedSchema(categoryZod)

const titleZod = z.object({
  categoryId: z.string().min(1, 'Kategori buku wajib dipilih'),
  title: z
    .string()
    .trim()
    .min(1, 'Judul buku wajib diisi')
    .max(255, 'Judul maksimal 255 karakter'),
  author: z
    .string()
    .trim()
    .min(1, 'Pengarang wajib diisi')
    .max(255, 'Pengarang maksimal 255 karakter'),
  publisher: z.string().max(255, 'Penerbit maksimal 255 karakter'),
  publishYear: z
    .number()
    .int()
    .min(1900, 'Tahun minimal 1900')
    .max(2100, 'Tahun maksimal 2100')
    .nullable()
    .optional(),
  isbn: z.string().max(32, 'ISBN maksimal 32 karakter'),
  ddcCode: z.string().max(32, 'Kode DDC maksimal 32 karakter'),
  shelfLocation: z.string().max(64, 'Lokasi rak maksimal 64 karakter'),
  language: z.string().trim().min(1, 'Bahasa wajib diisi').max(32),
  description: z.string().max(1000, 'Deskripsi maksimal 1000 karakter'),
})

export type TitleFormValues = z.infer<typeof titleZod>
export const titleFormSchema = toTypedSchema(titleZod)

export function normalizePublishYear(
  value: string | number | null | undefined,
): number | null {
  if (value === null || value === undefined || value === '' || value === 0) {
    return null
  }
  const num = typeof value === 'number' ? value : Number(value)
  return Number.isFinite(num) && num !== 0 ? num : null
}

function emptyToNull(raw: string): string | null {
  const trimmed = raw.trim()
  return trimmed.length > 0 ? trimmed : null
}

export function toCreateTitleInput(form: TitleFormValues): CreateTitleInput {
  return {
    categoryId: form.categoryId,
    title: form.title.trim(),
    author: form.author.trim(),
    publisher: emptyToNull(form.publisher),
    publishYear: normalizePublishYear(form.publishYear),
    isbn: emptyToNull(form.isbn),
    ddcCode: emptyToNull(form.ddcCode),
    shelfLocation: emptyToNull(form.shelfLocation),
    language: form.language.trim() || 'id',
    description: emptyToNull(form.description),
  }
}

export function toUpdateTitleInput(form: TitleFormValues): UpdateTitleInput {
  return {
    categoryId: form.categoryId,
    title: form.title.trim(),
    author: form.author.trim(),
    publisher: emptyToNull(form.publisher),
    publishYear: normalizePublishYear(form.publishYear),
    isbn: emptyToNull(form.isbn),
    ddcCode: emptyToNull(form.ddcCode),
    shelfLocation: emptyToNull(form.shelfLocation),
    language: form.language.trim() || 'id',
    description: emptyToNull(form.description),
  }
}

const createCopyZod = z.object({
  copyCode: z
    .string()
    .trim()
    .min(1, 'Kode eksemplar wajib diisi')
    .max(64, 'Kode eksemplar maksimal 64 karakter'),
  condition: z.enum(['GOOD', 'DAMAGED', 'LOST']),
  acquisitionSource: z.enum(['BOS', 'GRANT', 'PURCHASE', 'OTHER']),
  acquiredAt: z.string(),
  notes: z.string().max(500, 'Catatan maksimal 500 karakter'),
})

export const createCopyFormSchema = toTypedSchema(createCopyZod)

const updateCopyZod = z.object({
  condition: z.enum(['GOOD', 'DAMAGED', 'LOST']),
  status: z.enum(['AVAILABLE', 'MAINTENANCE', 'RETIRED']),
  notes: z.string().max(500, 'Catatan maksimal 500 karakter'),
})

export type UpdateCopyFormValues = z.infer<typeof updateCopyZod>
export const updateCopyFormSchema = toTypedSchema(updateCopyZod)

export function toUpdateCopyInput(form: UpdateCopyFormValues): UpdateCopyInput {
  return {
    condition: form.condition,
    status: form.status,
    notes: emptyToNull(form.notes),
  }
}
