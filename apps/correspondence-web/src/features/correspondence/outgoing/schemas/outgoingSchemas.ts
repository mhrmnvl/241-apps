import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { OutgoingLetterMode, OutgoingLetterStatus } from '../types'

const MAX_ARCHIVE_BYTES = 5 * 1024 * 1024
const ALLOWED_ARCHIVE_TYPES = new Set([
  'application/pdf',
  'image/png',
  'image/jpeg',
  'image/webp',
])

export function validateArchiveUpload(file: File): string | null {
  if (!ALLOWED_ARCHIVE_TYPES.has(file.type)) {
    return 'Format berkas harus PDF, PNG, JPG, atau WebP.'
  }
  if (file.size === 0) {
    return 'Berkas arsip kosong atau tidak valid.'
  }
  if (file.size > MAX_ARCHIVE_BYTES) {
    return 'Ukuran berkas maksimal 5 MB.'
  }
  return null
}

export const OUTGOING_STATUS_LABELS: Record<OutgoingLetterStatus, string> = {
  DRAFT: 'Draf',
  RESERVED: 'Nomor Dipesan',
  ISSUED: 'Terbit',
  VOIDED: 'Dibatalkan',
}

export const OUTGOING_STATUS_VARIANTS: Record<
  OutgoingLetterStatus,
  'secondary' | 'warning' | 'success' | 'destructive'
> = {
  DRAFT: 'secondary',
  RESERVED: 'warning',
  ISSUED: 'success',
  VOIDED: 'destructive',
}

export const OUTGOING_MODE_LABELS: Record<OutgoingLetterMode, string> = {
  COMPOSED: 'Susun di Aplikasi',
  EXTERNAL_UPLOAD: 'Arsip Eksternal',
  RESERVED_ONLY: 'Reservasi Nomor',
}

export const reserveNumberZod = z.object({
  categoryId: z.uuid('Pilih kategori surat'),
  letterDate: z.string().min(1, 'Tanggal surat wajib diisi'),
  city: z
    .string()
    .trim()
    .min(1, 'Kota surat wajib diisi')
    .max(80, 'Maksimal 80 karakter'),
  subject: z.string().trim().max(300, 'Maksimal 300 karakter'),
  recipientSummary: z.string().trim().max(255, 'Maksimal 255 karakter'),
  notes: z.string().trim().max(1000, 'Maksimal 1000 karakter'),
})

export const externalUploadZod = z.object({
  categoryId: z.uuid('Pilih kategori surat'),
  letterDate: z.string().min(1, 'Tanggal surat wajib diisi'),
  city: z
    .string()
    .trim()
    .min(1, 'Kota surat wajib diisi')
    .max(80, 'Maksimal 80 karakter'),
  subject: z
    .string()
    .trim()
    .min(1, 'Perihal surat wajib diisi')
    .max(300, 'Maksimal 300 karakter'),
  recipientSummary: z.string().trim().max(255, 'Maksimal 255 karakter'),
  notes: z.string().trim().max(1000, 'Maksimal 1000 karakter'),
  issueImmediately: z.boolean(),
})

export const voidLetterZod = z.object({
  voidReason: z
    .string()
    .trim()
    .min(1, 'Alasan pembatalan wajib diisi')
    .max(300, 'Maksimal 300 karakter'),
})

export type ReserveNumberFormValues = z.infer<typeof reserveNumberZod>
export type ExternalUploadFormValues = z.infer<typeof externalUploadZod>
export type VoidLetterFormValues = z.infer<typeof voidLetterZod>

export const reserveNumberSchema = toTypedSchema(reserveNumberZod)
export const externalUploadSchema = toTypedSchema(externalUploadZod)
export const voidLetterSchema = toTypedSchema(voidLetterZod)
