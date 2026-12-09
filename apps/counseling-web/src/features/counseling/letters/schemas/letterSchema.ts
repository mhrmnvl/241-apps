import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

const subjectDraftSchema = z.object({
  studentId: z.string(),
  name: z.string(),
  classOrRole: z.string(),
  institution: z.string(),
})

const baseLetterZod = z.object({
  letterType: z.enum([
    'PARENT_SUMMONS',
    'WARNING_LETTER',
    'STATEMENT_LETTER',
    'DISPENSATION',
    'ATTENDANCE_NOTICE',
  ]),
  semesterId: z.string(),
  academicYearLabel: z.string().max(30),
  letterDate: z.string().trim().min(1, 'Tanggal surat wajib diisi'),
  city: z.string().max(80),
  subject: z
    .string()
    .trim()
    .min(1, 'Perihal surat wajib diisi')
    .max(300, 'Perihal maksimal 300 karakter'),
  attachmentLabel: z.string().max(100),
  subjectKind: z.enum(['STUDENT', 'EXTERNAL_PERSON']),
  studentId: z.string(),
  subjects: z.array(subjectDraftSchema),
  recipientName: z.string().max(200),
  recipientAddress: z.string().max(255),
  parentName: z.string().max(150),
  birthPlaceDate: z.string().max(120),
  bodyText: z.string(),
  incidentId: z.string(),
  caseId: z.string(),
  activityId: z.string(),
  primarySignerId: z.string(),
  secondarySignerId: z.string(),
  includeStudentSignature: z.boolean(),
  includeParentSignature: z.boolean(),
  useDigitalSignature: z.boolean(),
  useDigitalStamp: z.boolean(),
  notes: z.string().max(2000),
  meetingDate: z.string(),
  meetingDay: z.string().max(30),
  meetingTime: z.string().max(50),
  meetingPlace: z.string().max(200),
  purpose: z.string().max(500),
  warningLevel: z.number().int(),
  ethicsArticle: z.string().max(120),
  ethicsDescription: z.string().max(1000),
  escalationNote: z.string().max(500),
  commitments: z.array(z.string().max(300)),
  consequenceNote: z.string().max(500),
  activityName: z.string().max(200),
  startDate: z.string(),
  endDate: z.string(),
  startTime: z.string().max(20),
  endTime: z.string().max(20),
  reason: z.string().max(500),
  roleInActivity: z.string().max(150),
  periodLabel: z.string().max(100),
  attendancePercent: z.number().int(),
  sickDays: z.number().int().min(0),
  excusedDays: z.number().int().min(0),
  absentDays: z.number().int().min(0),
})

export type LetterFormValues = z.infer<typeof baseLetterZod>

const TIME_HM_RE = /^([01]\d|2[0-3]):[0-5]\d$/

function addIssue(ctx: z.RefinementCtx, path: string, message: string) {
  ctx.addIssue({ code: 'custom', path: [path], message })
}

function validateSummonsOrWarning(
  data: LetterFormValues,
  ctx: z.RefinementCtx,
) {
  if (data.letterType === 'PARENT_SUMMONS') {
    if (!data.meetingDate.trim())
      addIssue(ctx, 'meetingDate', 'Tanggal pertemuan wajib diisi')
    if (!data.meetingTime.trim())
      addIssue(ctx, 'meetingTime', 'Waktu pertemuan wajib diisi')
    else if (!TIME_HM_RE.test(data.meetingTime.trim()))
      addIssue(ctx, 'meetingTime', 'Format waktu pertemuan harus HH:mm')
    if (!data.meetingPlace.trim())
      addIssue(ctx, 'meetingPlace', 'Tempat pertemuan wajib diisi')
    if (!data.purpose.trim())
      addIssue(ctx, 'purpose', 'Keperluan panggilan wajib diisi')
    return
  }
  if (data.warningLevel < 1 || data.warningLevel > 3)
    addIssue(ctx, 'warningLevel', 'Tingkat SP harus 1, 2, atau 3')
  if (!data.ethicsArticle.trim())
    addIssue(ctx, 'ethicsArticle', 'Pasal pelanggaran wajib diisi')
  if (!data.ethicsDescription.trim())
    addIssue(ctx, 'ethicsDescription', 'Deskripsi pelanggaran wajib diisi')
}

function validateOtherTypes(data: LetterFormValues, ctx: z.RefinementCtx) {
  if (data.letterType === 'STATEMENT_LETTER') {
    if (!data.ethicsArticle.trim())
      addIssue(ctx, 'ethicsArticle', 'Pasal pelanggaran wajib diisi')
    if (!data.ethicsDescription.trim())
      addIssue(ctx, 'ethicsDescription', 'Deskripsi pelanggaran wajib diisi')
    const clean = data.commitments.map((c) => c.trim()).filter(Boolean)
    if (clean.length === 0 || clean.length > 15)
      addIssue(ctx, 'commitments', 'Isi 1 sampai 15 butir komitmen')
    return
  }
  if (data.letterType === 'DISPENSATION') {
    if (!data.activityName.trim())
      addIssue(ctx, 'activityName', 'Nama kegiatan wajib diisi')
    if (!data.startDate.trim())
      addIssue(ctx, 'startDate', 'Tanggal mulai wajib diisi')
    if (!data.endDate.trim())
      addIssue(ctx, 'endDate', 'Tanggal selesai wajib diisi')
    if (data.startDate && data.endDate && data.endDate < data.startDate)
      addIssue(ctx, 'endDate', 'Tanggal selesai minimal sama dengan mulai')
    if (data.startTime.trim() && !TIME_HM_RE.test(data.startTime.trim()))
      addIssue(ctx, 'startTime', 'Format jam mulai harus HH:mm')
    if (data.endTime.trim() && !TIME_HM_RE.test(data.endTime.trim()))
      addIssue(ctx, 'endTime', 'Format jam selesai harus HH:mm')
    if (!data.reason.trim())
      addIssue(ctx, 'reason', 'Alasan dispensasi wajib diisi')
    return
  }
  if (!data.periodLabel.trim())
    addIssue(ctx, 'periodLabel', 'Periode kehadiran wajib diisi')
  if (!data.academicYearLabel.trim())
    addIssue(ctx, 'academicYearLabel', 'Tahun ajaran wajib diisi')
  if (data.attendancePercent < 0 || data.attendancePercent > 100)
    addIssue(ctx, 'attendancePercent', 'Persentase harus 0 sampai 100')
}

export const letterFormZod = baseLetterZod.superRefine((data, ctx) => {
  if (
    data.letterType === 'PARENT_SUMMONS' ||
    data.letterType === 'WARNING_LETTER'
  ) {
    validateSummonsOrWarning(data, ctx)
  } else {
    validateOtherTypes(data, ctx)
  }
  if (data.letterType === 'DISPENSATION') {
    if (data.subjects.length === 0) {
      addIssue(ctx, 'subjects', 'Minimal 1 subjek dispensasi wajib diisi')
    } else if (
      data.subjectKind === 'STUDENT' &&
      data.subjects.some((s) => !s.studentId.trim())
    ) {
      addIssue(ctx, 'subjects', 'Semua baris santri wajib dipilih')
    } else if (
      data.subjectKind === 'EXTERNAL_PERSON' &&
      data.subjects.some((s) => !s.name.trim())
    ) {
      addIssue(ctx, 'subjects', 'Nama peserta eksternal wajib diisi')
    }
  } else if (!data.studentId.trim()) {
    addIssue(ctx, 'studentId', 'Santri wajib dipilih')
  }
})

export const voidLetterZod = z.object({
  voidReason: z
    .string()
    .trim()
    .min(1, 'Alasan pembatalan wajib diisi')
    .max(300, 'Alasan maksimal 300 karakter'),
})

export type VoidLetterValues = z.infer<typeof voidLetterZod>
export const letterFormSchema = toTypedSchema(letterFormZod)
export const voidLetterSchema = toTypedSchema(voidLetterZod)
