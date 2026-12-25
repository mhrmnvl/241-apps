import type { components } from '@mts241alikhlash/employee-api'

export type PayslipDetail = components['schemas']['PayslipDetailDto']
export type PayslipAttendance = components['schemas']['PayslipAttendance']
export type PayslipLine = components['schemas']['PayslipLineDto']

export const ATTENDANCE_LABEL: Record<keyof PayslipAttendance, string> = {
  presentDays: 'Hari hadir',
  absentDays: 'Hari alpa',
  lateCount: 'Kali terlambat',
  lateMinutes: 'Menit terlambat',
  earlyLeaveCount: 'Pulang cepat',
  leaveDays: 'Hari izin',
  officialDutyDays: 'Dinas luar',
}
