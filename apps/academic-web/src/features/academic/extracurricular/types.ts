import type { components } from '@mts241alikhlash/academic-api'

export type Extracurricular = components['schemas']['ExtracurricularDto']
export type ExtracurricularSchedule =
  components['schemas']['ExtracurricularScheduleDto']
export type SaveExtracurricularPayload =
  components['schemas']['SaveExtracurricularInput']
export type SaveExtracurricularSchedulePayload =
  components['schemas']['SaveExtracurricularScheduleInput']

export const DAY_LABELS = [
  '',
  'Senin',
  'Selasa',
  'Rabu',
  'Kamis',
  'Jumat',
  'Sabtu',
  'Ahad',
] as const

export interface ScheduleDraft {
  dayOfWeek: number
  startTime: string
  endTime: string
  place: string
}

export interface ExtracurricularColumnActions {
  employeeName: (employeeId: string | null | undefined) => string
  canManage: boolean
  canManageMembers: boolean
  onOpenMembers: (item: Extracurricular) => void
  onEdit: (item: Extracurricular) => void
  onDelete: (
    item: Extracurricular,
    callbacks: { closeAlert: () => void; setLoading: (state: boolean) => void },
  ) => Promise<void>
}
