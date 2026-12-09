import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { CreateActivityInput, UpdateActivityInput } from '../types'

export const activityFormZod = z
  .object({
    title: z
      .string()
      .trim()
      .min(1, 'Judul kegiatan wajib diisi')
      .max(200, 'Judul kegiatan maksimal 200 karakter'),
    category: z.enum([
      'LDKS',
      'MABIT',
      'MATSAMA',
      'TAHFIDZ',
      'COMPETITION',
      'SOCIAL',
      'OTHER',
    ]),
    semesterId: z.string(),
    academicYearLabel: z
      .string()
      .max(30, 'Label tahun ajaran maksimal 30 karakter'),
    startDate: z.string().trim().min(1, 'Tanggal mulai wajib diisi'),
    endDate: z.string().trim().min(1, 'Tanggal selesai wajib diisi'),
    location: z.string().max(200, 'Lokasi kegiatan maksimal 200 karakter'),
    picUserId: z.string(),
    participantCount: z
      .string()
      .refine(
        (val) => !val.trim() || /^\d+$/.test(val.trim()),
        'Jumlah peserta harus berupa bilangan bulat non-negatif',
      ),
    status: z.enum(['PLANNED', 'ONGOING', 'COMPLETED', 'ARCHIVED']),
    summary: z.string(),
  })
  .refine(
    (data) =>
      !data.startDate.trim() ||
      !data.endDate.trim() ||
      data.endDate >= data.startDate,
    {
      message: 'Tanggal selesai harus sama dengan atau setelah tanggal mulai',
      path: ['endDate'],
    },
  )

export const activityDocumentUploadZod = z.object({
  docType: z.enum([
    'PROPOSAL',
    'RUNDOWN',
    'ATTENDANCE_LIST',
    'MATERIAL',
    'RAB',
    'LPJ',
    'PHOTO',
    'LETTER',
    'OTHER',
  ]),
  title: z
    .string()
    .trim()
    .min(1, 'Judul dokumen wajib diisi')
    .max(200, 'Judul dokumen maksimal 200 karakter'),
  notes: z.string().max(300, 'Catatan dokumen maksimal 300 karakter'),
})

export type ActivityFormValues = z.infer<typeof activityFormZod>
export type ActivityDocumentUploadValues = z.infer<
  typeof activityDocumentUploadZod
>

export const activityFormSchema = toTypedSchema(activityFormZod)
export const activityDocumentUploadSchema = toTypedSchema(
  activityDocumentUploadZod,
)

function emptyToNull(raw: string): string | null {
  const trimmed = raw.trim()
  return trimmed.length > 0 ? trimmed : null
}

function parseParticipantCount(raw: string): number | null {
  const trimmed = raw.trim()
  return trimmed.length > 0 ? Number(trimmed) : null
}

export function toCreateActivityInput(
  form: ActivityFormValues,
): CreateActivityInput {
  return {
    title: form.title.trim(),
    category: form.category,
    semesterId: emptyToNull(form.semesterId),
    academicYearLabel: emptyToNull(form.academicYearLabel),
    startDate: form.startDate.trim(),
    endDate: form.endDate.trim(),
    location: emptyToNull(form.location),
    picUserId: emptyToNull(form.picUserId),
    participantCount: parseParticipantCount(form.participantCount),
    status: form.status,
    summary: emptyToNull(form.summary),
  }
}

export function toUpdateActivityInput(
  form: ActivityFormValues,
): UpdateActivityInput {
  return {
    title: form.title.trim(),
    category: form.category,
    semesterId: emptyToNull(form.semesterId),
    academicYearLabel: emptyToNull(form.academicYearLabel),
    startDate: form.startDate.trim(),
    endDate: form.endDate.trim(),
    location: emptyToNull(form.location),
    picUserId: emptyToNull(form.picUserId),
    participantCount: parseParticipantCount(form.participantCount),
    status: form.status,
    summary: emptyToNull(form.summary),
  }
}
