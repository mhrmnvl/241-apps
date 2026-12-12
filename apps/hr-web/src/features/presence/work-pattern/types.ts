import type { components } from '@mts241alikhlash/presence-api'

export type WorkPattern = components['schemas']['WorkPatternWithDaysDto']
export type WorkPatternSummary = components['schemas']['WorkPatternDto']
export type WorkPatternDay = components['schemas']['WorkPatternDayInput']
export type CreateWorkPatternInput =
  components['schemas']['CreateWorkPatternInput']
export type UpdateWorkPatternInput =
  components['schemas']['UpdateWorkPatternInput']
export type WorkPatternAssignment =
  components['schemas']['WorkPatternAssignmentDto']
export type CreateWorkPatternAssignmentInput =
  components['schemas']['CreateWorkPatternAssignmentInput']
export type NonWorkingDay = components['schemas']['NonWorkingDayDto']
export type BulkNonWorkingDayItem =
  components['schemas']['BulkNonWorkingDayItemInput']
export type NonWorkingDayImportResult =
  components['schemas']['NonWorkingDayImportDto']
export type AttendancePeriod = components['schemas']['AttendancePeriodDto']
export type AttendancePeriodStatus =
  components['schemas']['AttendancePeriodStatus']

export interface AttendancePeriodRow {
  month: number
  label: string
  status: AttendancePeriodStatus
}

export const WEEKDAY_LABEL: Record<number, string> = {
  1: 'Senin',
  2: 'Selasa',
  3: 'Rabu',
  4: 'Kamis',
  5: 'Jumat',
  6: 'Sabtu',
  7: 'Minggu',
}
