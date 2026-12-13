import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { CreateLeaveTypeInput, UpdateLeaveTypeInput } from '../types'

const optionalQuota = z.preprocess(
  (value) => (value === '' || value === null ? undefined : value),
  z.coerce
    .number()
    .int()
    .min(1, 'Kuota minimal 1 hari.')
    .max(365, 'Kuota maksimal 365 hari.')
    .optional(),
)

export const leaveTypeSchema = z
  .object({
    code: z
      .string()
      .trim()
      .min(2, 'Kode wajib diisi.')
      .regex(/^[A-Z][A-Z0-9_]*$/, 'Gunakan HURUF_BESAR_DAN_GARIS_BAWAH.'),
    name: z.string().trim().min(2, 'Nama wajib diisi.'),
    treatment: z.enum(['ON_LEAVE', 'OFFICIAL_DUTY']),
    appliesTo: z.enum(['STUDENT', 'EMPLOYEE']),
    consumesQuota: z.boolean().default(false),
    annualQuota: optionalQuota,
    requiresDocument: z.boolean().default(false),
    isActive: z.boolean().default(true),
  })
  .refine((value) => !value.consumesQuota || (value.annualQuota ?? 0) >= 1, {
    message: 'Jenis yang memakai kuota harus punya kuota tahunan (1–365).',
    path: ['annualQuota'],
  })
  .refine((value) => value.consumesQuota || value.annualQuota === undefined, {
    message: 'Kuota tahunan hanya berlaku untuk jenis yang memakai kuota.',
    path: ['annualQuota'],
  })

export const leaveTypeTypedSchema = toTypedSchema(leaveTypeSchema)

export type LeaveTypeFormValues = z.infer<typeof leaveTypeSchema>

export function buildLeaveTypePayload(
  values: LeaveTypeFormValues,
): CreateLeaveTypeInput & UpdateLeaveTypeInput {
  return {
    code: values.code.trim(),
    name: values.name.trim(),
    treatment: values.treatment,
    appliesTo: values.appliesTo,
    consumesQuota: values.consumesQuota,
    annualQuota: values.consumesQuota ? (values.annualQuota ?? null) : null,
    requiresDocument: values.requiresDocument,
    isActive: values.isActive,
  }
}
