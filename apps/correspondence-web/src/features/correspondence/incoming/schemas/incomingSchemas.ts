import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { validateArchiveUpload } from '@/features/correspondence/outgoing/schemas/outgoingSchemas'
import type {
  DispositionStatus,
  DispositionStatusFilter,
  IncomingLetter,
  IncomingLetterUrgency,
} from '../types'

export { validateArchiveUpload }

export const INCOMING_URGENCY_LABELS: Record<IncomingLetterUrgency, string> = {
  NORMAL: 'Biasa',
  IMPORTANT: 'Penting',
  URGENT: 'Segera',
}

export const INCOMING_URGENCY_VARIANTS: Record<
  IncomingLetterUrgency,
  'secondary' | 'warning' | 'destructive'
> = {
  NORMAL: 'secondary',
  IMPORTANT: 'warning',
  URGENT: 'destructive',
}

export const DISPOSITION_STATUS_LABELS: Record<DispositionStatus, string> = {
  PENDING: 'Menunggu',
  IN_PROGRESS: 'Diproses',
  COMPLETED: 'Selesai',
}

export const DISPOSITION_STATUS_VARIANTS: Record<
  DispositionStatus,
  'warning' | 'info' | 'success'
> = {
  PENDING: 'warning',
  IN_PROGRESS: 'info',
  COMPLETED: 'success',
}

export const DISPOSITION_FILTER_LABELS: Record<
  DispositionStatusFilter,
  string
> = {
  NONE: 'Belum Disposisi',
  PENDING: 'Menunggu',
  IN_PROGRESS: 'Diproses',
  COMPLETED: 'Selesai',
}

export function formatAgendaNumber(year: number, number: number): string {
  return `${String(number).padStart(3, '0')}/${year}`
}

export function dispositionBadge(
  letter: Pick<IncomingLetter, 'dispositionStatus' | 'dispositions'>,
): {
  label: string
  variant: 'secondary' | 'warning' | 'info' | 'success'
} {
  const status = letter.dispositionStatus
  const count = letter.dispositions.length
  return {
    label: `${DISPOSITION_FILTER_LABELS[status]}${count > 1 ? ` (${count})` : ''}`,
    variant:
      status === 'NONE' ? 'secondary' : DISPOSITION_STATUS_VARIANTS[status],
  }
}

export function formatFileSize(bytes: number | null | undefined): string {
  if (!bytes || bytes <= 0) return ''
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

export const incomingLetterFormZod = z.object({
  originLetterNumber: z
    .string()
    .trim()
    .min(1, 'Nomor surat asal wajib diisi')
    .max(150, 'Maksimal 150 karakter'),
  senderName: z
    .string()
    .trim()
    .min(1, 'Pengirim surat wajib diisi')
    .max(200, 'Maksimal 200 karakter'),
  letterDate: z.string().min(1, 'Tanggal surat wajib diisi'),
  receivedDate: z.string().min(1, 'Tanggal terima wajib diisi'),
  subject: z
    .string()
    .trim()
    .min(1, 'Perihal surat wajib diisi')
    .max(300, 'Maksimal 300 karakter'),
  urgency: z.enum(['NORMAL', 'IMPORTANT', 'URGENT']),
  summary: z.string().trim().max(2000, 'Maksimal 2000 karakter'),
})

export const dispositionFormZod = z
  .object({
    isEdit: z.boolean(),
    assigneeUserId: z.string().trim(),
    assigneeName: z.string().trim().max(150, 'Maksimal 150 karakter'),
    assigneePosition: z.string().trim().max(150, 'Maksimal 150 karakter'),
    instruction: z
      .string()
      .trim()
      .min(1, 'Instruksi disposisi wajib diisi')
      .max(2000, 'Maksimal 2000 karakter'),
    dueDate: z.string().trim(),
  })
  .superRefine((data, ctx) => {
    if (data.isEdit) return
    if (!z.uuid().safeParse(data.assigneeUserId).success) {
      ctx.addIssue({
        code: 'custom',
        path: ['assigneeUserId'],
        message: 'Pilih pegawai atau isi UUID akun pegawai yang valid',
      })
    }
    if (!data.assigneeName) {
      ctx.addIssue({
        code: 'custom',
        path: ['assigneeName'],
        message: 'Nama penerima wajib diisi',
      })
    }
  })

export const dispositionStatusZod = z.object({
  status: z.enum(['PENDING', 'IN_PROGRESS', 'COMPLETED']),
  completionNote: z.string().trim().max(2000, 'Maksimal 2000 karakter'),
})

export type IncomingLetterFormValues = z.infer<typeof incomingLetterFormZod>
export type DispositionFormValues = z.infer<typeof dispositionFormZod>
export type DispositionStatusFormValues = z.infer<typeof dispositionStatusZod>

export const incomingLetterFormSchema = toTypedSchema(incomingLetterFormZod)
export const dispositionFormSchema = toTypedSchema(dispositionFormZod)
export const dispositionStatusSchema = toTypedSchema(dispositionStatusZod)
