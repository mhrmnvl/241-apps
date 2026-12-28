import type { BadgeVariant } from '@mts241alikhlash/ui/badge'
import { examTypeLabel } from '@/features/exam-shared/examType'
import type {
  ExamScheduleStatus,
  MakeupReason,
  MakeupRefusal,
  ParticipantStatus,
  ExamSessionStatus,
  SchedulePhase,
} from './schedule'

export { examTypeLabel }

const STATUS_LABELS: Record<ExamScheduleStatus, string> = {
  SCHEDULED: 'Terjadwal',
  CANCELLED: 'Dibatalkan',
}

const PHASE_LABELS: Record<SchedulePhase, string> = {
  CANCELLED: 'Dibatalkan',
  UPCOMING: 'Belum mulai',
  OPEN: 'Berlangsung',
  FINISHED: 'Selesai',
}

const PHASE_VARIANTS: Record<SchedulePhase, BadgeVariant> = {
  CANCELLED: 'secondary',
  UPCOMING: 'info',
  OPEN: 'warning',
  FINISHED: 'success',
}

export const scheduleStatusLabel = (status: ExamScheduleStatus): string =>
  STATUS_LABELS[status]

export const phaseLabel = (phase: SchedulePhase): string => PHASE_LABELS[phase]

export const phaseVariant = (phase: SchedulePhase): BadgeVariant =>
  PHASE_VARIANTS[phase]

const SESSION_LABELS: Record<ExamSessionStatus, string> = {
  IN_PROGRESS: 'Mengerjakan',
  SUBMITTED: 'Menunggu penilaian',
  EXPIRED: 'Waktu habis',
  GRADED: 'Selesai dinilai',
}

const SESSION_VARIANTS: Record<ExamSessionStatus, BadgeVariant> = {
  IN_PROGRESS: 'info',
  SUBMITTED: 'warning',
  EXPIRED: 'secondary',
  GRADED: 'success',
}

export const sessionStatusVariant = (status: ExamSessionStatus): BadgeVariant =>
  SESSION_VARIANTS[status]

export const sessionStatusLabel = (status: ExamSessionStatus): string =>
  SESSION_LABELS[status]

const REASON_LABELS: Record<MakeupReason, string> = {
  SICK: 'Sakit',
  PERMITTED: 'Izin',
  ABSENT: 'Tanpa keterangan',
  OTHER: 'Lainnya',
}

const REFUSAL_LABELS: Record<MakeupRefusal, string> = {
  ALREADY_SAT: 'Sudah mengikuti ujian',
  IN_PROGRESS: 'Sedang mengerjakan',
  ON_LIVE_MAKEUP: 'Sudah di susulan lain',
}

const PARTICIPANT_LABELS: Record<ParticipantStatus, string> = {
  WAITING: 'Menunggu',
  SAT_REGULAR: 'Sudah ikut ujian utama',
  IN_PROGRESS: 'Mengerjakan',
  DONE: 'Selesai',
}

const PARTICIPANT_VARIANTS: Record<ParticipantStatus, BadgeVariant> = {
  WAITING: 'warning',
  SAT_REGULAR: 'secondary',
  IN_PROGRESS: 'info',
  DONE: 'success',
}

export const participantStatusVariant = (
  status: ParticipantStatus,
): BadgeVariant => PARTICIPANT_VARIANTS[status]

export const reasonLabel = (reason: MakeupReason): string =>
  REASON_LABELS[reason]

export const refusalLabel = (refusal: MakeupRefusal): string =>
  REFUSAL_LABELS[refusal]

export const participantStatusLabel = (status: ParticipantStatus): string =>
  PARTICIPANT_LABELS[status]
