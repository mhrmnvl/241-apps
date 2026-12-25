import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const submitLeaveSchema = z
  .object({
    leaveTypeId: z.string().min(1, 'Pilih jenis izin atau cuti.'),
    startDate: z.string().min(10, 'Pilih tanggal mulai.'),
    endDate: z.string().min(10, 'Pilih tanggal selesai.'),
    reason: z
      .string()
      .trim()
      .min(3, 'Alasan minimal 3 karakter.')
      .max(500, 'Alasan maksimal 500 karakter.'),
  })
  .refine((value) => value.endDate >= value.startDate, {
    message: 'Tanggal selesai tidak boleh sebelum tanggal mulai.',
    path: ['endDate'],
  })

export const rejectLeaveSchema = z.object({
  reason: z
    .string()
    .trim()
    .min(3, 'Alasan penolakan minimal 3 karakter.')
    .max(500, 'Alasan penolakan maksimal 500 karakter.'),
})

export const submitLeaveTypedSchema = toTypedSchema(submitLeaveSchema)
export const rejectLeaveTypedSchema = toTypedSchema(rejectLeaveSchema)
