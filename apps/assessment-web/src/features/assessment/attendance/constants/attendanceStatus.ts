import { ATTENDANCE_STATUS_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import type { AttendanceStatus } from '../types'

export const ATTENDANCE_STATUS_OPTIONS: {
  value: AttendanceStatus
  label: string
}[] = [
  { value: 'PRESENT', label: ATTENDANCE_STATUS_LABELS.PRESENT },
  { value: 'SICK', label: ATTENDANCE_STATUS_LABELS.SICK },
  { value: 'EXCUSED', label: ATTENDANCE_STATUS_LABELS.EXCUSED },
  { value: 'ABSENT', label: ATTENDANCE_STATUS_LABELS.ABSENT },
  { value: 'LATE', label: ATTENDANCE_STATUS_LABELS.LATE },
]

export const ATTENDANCE_BADGE_VARIANT: Record<
  AttendanceStatus,
  'success' | 'warning' | 'info' | 'secondary' | 'destructive'
> = {
  PRESENT: 'success',
  LATE: 'warning',
  SICK: 'info',
  EXCUSED: 'secondary',
  ABSENT: 'destructive',
}

export const ATTENDANCE_TEXT_CLASS: Record<AttendanceStatus, string> = {
  PRESENT: 'text-success',
  LATE: 'text-warning',
  SICK: 'text-info',
  EXCUSED: 'text-muted-foreground',
  ABSENT: 'text-destructive',
}

export function toAttendanceStatus(value: unknown): AttendanceStatus | null {
  const match = ATTENDANCE_STATUS_OPTIONS.find(
    (option) => option.value === value,
  )
  return match?.value ?? null
}

export interface AttendanceSummary {
  total: number
  present: number
  late: number
  excused: number
  sick: number
  absent: number
  undecided: number
}

export function summarizeAttendance(
  rows: { status: AttendanceStatus; needsDecision?: boolean }[],
): AttendanceSummary {
  const summary: AttendanceSummary = {
    total: rows.length,
    present: 0,
    late: 0,
    excused: 0,
    sick: 0,
    absent: 0,
    undecided: 0,
  }
  for (const row of rows) {
    if (row.needsDecision) summary.undecided += 1
    if (row.status === 'PRESENT') summary.present += 1
    else if (row.status === 'LATE') summary.late += 1
    else if (row.status === 'EXCUSED') summary.excused += 1
    else if (row.status === 'SICK') summary.sick += 1
    else if (row.status === 'ABSENT') summary.absent += 1
  }
  return summary
}
