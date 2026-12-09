import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { CreateIncidentInput, UpdateIncidentInput } from '../types'

const HH_MM_RE = /^([01]\d|2[0-3]):[0-5]\d$/

export const violationFormZod = z.object({
  studentId: z.string().trim().min(1, 'Santri wajib dipilih'),
  ethicsRuleId: z.string(),
  occurredOn: z.string().trim().min(1, 'Tanggal kejadian wajib diisi'),
  occurredTime: z
    .string()
    .refine(
      (val) => !val.trim() || HH_MM_RE.test(val.trim()),
      'Format jam harus HH:mm (00:00 sampai 23:59)',
    ),
  severity: z.enum(['LIGHT', 'MODERATE', 'SEVERE']),
  points: z
    .number()
    .int('Poin harus berupa bilangan bulat')
    .min(0, 'Poin tidak boleh negatif'),
  summary: z
    .string()
    .trim()
    .min(1, 'Ringkasan pelanggaran wajib diisi')
    .max(300, 'Ringkasan maksimal 300 karakter'),
  chronology: z.string(),
  location: z.string().max(150, 'Lokasi maksimal 150 karakter'),
  actionTaken: z.string(),
  status: z.enum(['OPEN', 'FOLLOW_UP', 'RESOLVED']),
})

export const tardinessFormZod = z.object({
  studentId: z.string().trim().min(1, 'Santri wajib dipilih'),
  occurredOn: z.string().trim().min(1, 'Tanggal kesiangan wajib diisi'),
  occurredTime: z
    .string()
    .trim()
    .regex(HH_MM_RE, 'Jam datang wajib berformat HH:mm (00:00 sampai 23:59)'),
  summary: z
    .string()
    .trim()
    .min(1, 'Alasan kesiangan wajib diisi')
    .max(300, 'Alasan maksimal 300 karakter'),
  actionTaken: z.string(),
  status: z.enum(['OPEN', 'FOLLOW_UP', 'RESOLVED']),
})

export type ViolationFormValues = z.infer<typeof violationFormZod>
export type TardinessFormValues = z.infer<typeof tardinessFormZod>

export const violationFormSchema = toTypedSchema(violationFormZod)
export const tardinessFormSchema = toTypedSchema(tardinessFormZod)

function emptyToNull(raw: string): string | null {
  const trimmed = raw.trim()
  return trimmed.length > 0 ? trimmed : null
}

export function toCreateViolationInput(
  form: ViolationFormValues,
  semesterId?: string | null,
): CreateIncidentInput {
  return {
    kind: 'VIOLATION',
    studentId: form.studentId.trim(),
    ethicsRuleId: emptyToNull(form.ethicsRuleId),
    semesterId: semesterId ?? null,
    occurredOn: form.occurredOn.trim(),
    occurredTime: emptyToNull(form.occurredTime),
    severity: form.severity,
    points: form.points,
    summary: form.summary.trim(),
    chronology: emptyToNull(form.chronology),
    location: emptyToNull(form.location),
    actionTaken: emptyToNull(form.actionTaken),
  }
}

export function toUpdateViolationInput(
  form: ViolationFormValues,
): UpdateIncidentInput {
  return {
    ethicsRuleId: emptyToNull(form.ethicsRuleId),
    occurredOn: form.occurredOn.trim(),
    occurredTime: emptyToNull(form.occurredTime),
    severity: form.severity,
    points: form.points,
    summary: form.summary.trim(),
    chronology: emptyToNull(form.chronology),
    location: emptyToNull(form.location),
    actionTaken: emptyToNull(form.actionTaken),
    status: form.status,
  }
}

export function toCreateTardinessInput(
  form: TardinessFormValues,
  semesterId?: string | null,
): CreateIncidentInput {
  return {
    kind: 'TARDINESS',
    studentId: form.studentId.trim(),
    semesterId: semesterId ?? null,
    occurredOn: form.occurredOn.trim(),
    occurredTime: form.occurredTime.trim(),
    severity: 'LIGHT',
    points: 0,
    summary: form.summary.trim(),
    actionTaken: emptyToNull(form.actionTaken),
  }
}

export function toUpdateTardinessInput(
  form: TardinessFormValues,
): UpdateIncidentInput {
  return {
    occurredOn: form.occurredOn.trim(),
    occurredTime: form.occurredTime.trim(),
    summary: form.summary.trim(),
    actionTaken: emptyToNull(form.actionTaken),
    status: form.status,
  }
}
