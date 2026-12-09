import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type {
  CreateGatePassInput,
  GatePassDirection,
  UpdateGatePassInput,
} from '../types'

const HH_MM_RE = /^([01]\d|2[0-3]):[0-5]\d$/

export const gatePassFormZod = z
  .object({
    studentId: z.string().trim().min(1, 'Santri wajib dipilih'),
    passDate: z.string().trim().min(1, 'Tanggal izin wajib diisi'),
    direction: z.enum(['EXIT_RETURN', 'EXIT_EARLY']),
    reasonCategory: z.enum([
      'ILLNESS',
      'FAMILY',
      'COMPETITION',
      'SCHOOL_DUTY',
      'OTHER',
    ]),
    reason: z.string().trim().min(1, 'Alasan izin wajib diisi'),
    departureTime: z
      .string()
      .trim()
      .regex(HH_MM_RE, 'Jam keluar wajib berformat HH:mm (00:00 sampai 23:59)'),
    expectedReturnTime: z.string(),
    pickupPersonName: z
      .string()
      .max(150, 'Nama penjemput maksimal 150 karakter'),
    pickupPersonRelation: z
      .string()
      .max(60, 'Hubungan penjemput maksimal 60 karakter'),
    notes: z.string(),
  })
  .superRefine((data, ctx) => {
    const trimmed = data.expectedReturnTime.trim()
    if (
      data.direction === 'EXIT_RETURN' &&
      trimmed &&
      !HH_MM_RE.test(trimmed)
    ) {
      ctx.addIssue({
        code: 'custom',
        path: ['expectedReturnTime'],
        message:
          'Jam perkiraan kembali harus berformat HH:mm (00:00 sampai 23:59)',
      })
    }
  })

export const gatePassReturnZod = z.object({
  actualReturnTime: z
    .string()
    .trim()
    .regex(
      HH_MM_RE,
      'Jam kembali aktual wajib berformat HH:mm (00:00 sampai 23:59)',
    ),
  notes: z.string(),
})

export type GatePassFormValues = z.infer<typeof gatePassFormZod>
export type GatePassReturnValues = z.infer<typeof gatePassReturnZod>

export const gatePassFormSchema = toTypedSchema(gatePassFormZod)
export const gatePassReturnSchema = toTypedSchema(gatePassReturnZod)

export function emptyToNull(raw: string): string | null {
  const trimmed = raw.trim()
  return trimmed.length > 0 ? trimmed : null
}

export function toCreateGatePassInput(
  form: GatePassFormValues,
  semesterId?: string | null,
): CreateGatePassInput {
  return {
    studentId: form.studentId.trim(),
    semesterId: semesterId ?? null,
    passDate: form.passDate.trim(),
    direction: form.direction,
    reasonCategory: form.reasonCategory,
    reason: form.reason.trim(),
    departureTime: form.departureTime.trim(),
    expectedReturnTime:
      form.direction === 'EXIT_RETURN'
        ? emptyToNull(form.expectedReturnTime)
        : null,
    pickupPersonName: emptyToNull(form.pickupPersonName),
    pickupPersonRelation: emptyToNull(form.pickupPersonRelation),
    notes: emptyToNull(form.notes),
  }
}

export function toUpdateGatePassInput(
  form: GatePassFormValues,
  currentDirection: GatePassDirection,
  canChangeDirection: boolean,
): UpdateGatePassInput {
  return {
    passDate: form.passDate.trim(),
    ...(canChangeDirection && form.direction !== currentDirection
      ? { direction: form.direction }
      : {}),
    reasonCategory: form.reasonCategory,
    reason: form.reason.trim(),
    departureTime: form.departureTime.trim(),
    expectedReturnTime:
      form.direction === 'EXIT_RETURN'
        ? emptyToNull(form.expectedReturnTime)
        : null,
    pickupPersonName: emptyToNull(form.pickupPersonName),
    pickupPersonRelation: emptyToNull(form.pickupPersonRelation),
    notes: emptyToNull(form.notes),
  }
}

export function toReturnGatePassInput(
  form: GatePassReturnValues,
): UpdateGatePassInput {
  return {
    status: 'RETURNED',
    actualReturnTime: form.actualReturnTime.trim(),
    notes: emptyToNull(form.notes),
  }
}
