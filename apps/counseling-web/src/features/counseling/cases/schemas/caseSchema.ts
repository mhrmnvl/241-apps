import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type {
  CreateCaseInput,
  CreateSessionInput,
  UpdateCaseInput,
  UpdateSessionInput,
} from '../types'

const HH_MM_RE = /^([01]\d|2[0-3]):[0-5]\d$/

export const caseFormZod = z.object({
  studentId: z.string().trim().min(1, 'Santri wajib dipilih'),
  category: z.enum([
    'PERSONAL',
    'SOCIAL',
    'LEARNING',
    'WORSHIP_MORAL',
    'DISCIPLINE',
    'CAREER',
  ]),
  source: z.enum([
    'STUDENT_AFFAIRS',
    'COUNSELOR_INITIATIVE',
    'HOMEROOM_REFERRAL',
    'PARENT_REQUEST',
    'STUDENT_REQUEST',
  ]),
  title: z
    .string()
    .trim()
    .min(1, 'Judul kasus wajib diisi')
    .max(200, 'Judul kasus maksimal 200 karakter'),
  summary: z.string(),
  status: z.enum(['OPEN', 'IN_PROGRESS', 'MONITORING', 'RESOLVED', 'CLOSED']),
  assignedCounselorUserId: z.string(),
  openedOn: z.string().trim().min(1, 'Tanggal buka wajib diisi'),
})

export const sessionFormZod = z.object({
  sessionDate: z.string().trim().min(1, 'Tanggal sesi wajib diisi'),
  sessionTime: z
    .string()
    .refine(
      (val) => !val.trim() || HH_MM_RE.test(val.trim()),
      'Format jam harus HH:mm (00:00 sampai 23:59)',
    ),
  method: z.enum([
    'INDIVIDUAL',
    'GROUP',
    'MEDIATION',
    'PARENT_CONSULTATION',
    'HOME_VISIT',
  ]),
  location: z.string().max(150, 'Lokasi maksimal 150 karakter'),
  attendeesSummary: z.string().max(300, 'Peserta sesi maksimal 300 karakter'),
  confidentialNotes: z.string().trim().min(1, 'Catatan rahasia wajib diisi'),
  assessment: z.string(),
  actionPlan: z.string(),
  nextFollowUpDate: z.string(),
  counselorUserId: z.string(),
})

export type CaseFormValues = z.infer<typeof caseFormZod>
export type SessionFormValues = z.infer<typeof sessionFormZod>

export const caseFormSchema = toTypedSchema(caseFormZod)
export const sessionFormSchema = toTypedSchema(sessionFormZod)

function emptyToNull(raw: string): string | null {
  const trimmed = raw.trim()
  return trimmed.length > 0 ? trimmed : null
}

export function toCreateCaseInput(
  form: CaseFormValues,
  semesterId?: string | null,
): CreateCaseInput {
  return {
    studentId: form.studentId.trim(),
    semesterId: semesterId ?? null,
    category: form.category,
    source: form.source,
    title: form.title.trim(),
    summary: emptyToNull(form.summary),
    status: form.status,
    assignedCounselorUserId: emptyToNull(form.assignedCounselorUserId),
    openedOn: form.openedOn.trim(),
  }
}

export function toUpdateCaseInput(form: CaseFormValues): UpdateCaseInput {
  return {
    category: form.category,
    source: form.source,
    title: form.title.trim(),
    summary: emptyToNull(form.summary),
    status: form.status,
    assignedCounselorUserId: emptyToNull(form.assignedCounselorUserId),
    openedOn: form.openedOn.trim(),
  }
}

export function toCreateSessionInput(
  form: SessionFormValues,
): CreateSessionInput {
  return {
    sessionDate: form.sessionDate.trim(),
    sessionTime: emptyToNull(form.sessionTime),
    method: form.method,
    location: emptyToNull(form.location),
    attendeesSummary: emptyToNull(form.attendeesSummary),
    confidentialNotes: form.confidentialNotes.trim(),
    assessment: emptyToNull(form.assessment),
    actionPlan: emptyToNull(form.actionPlan),
    nextFollowUpDate: emptyToNull(form.nextFollowUpDate),
    counselorUserId: emptyToNull(form.counselorUserId),
  }
}

export function toUpdateSessionInput(
  form: SessionFormValues,
): UpdateSessionInput {
  return {
    sessionDate: form.sessionDate.trim(),
    sessionTime: emptyToNull(form.sessionTime),
    method: form.method,
    location: emptyToNull(form.location),
    attendeesSummary: emptyToNull(form.attendeesSummary),
    confidentialNotes: form.confidentialNotes.trim(),
    assessment: emptyToNull(form.assessment),
    actionPlan: emptyToNull(form.actionPlan),
    nextFollowUpDate: emptyToNull(form.nextFollowUpDate),
    counselorUserId: emptyToNull(form.counselorUserId) ?? undefined,
  }
}
