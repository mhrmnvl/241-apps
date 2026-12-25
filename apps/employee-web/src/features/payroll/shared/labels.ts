import type { components } from '@mts241alikhlash/employee-api'

export type SalaryComponentType = components['schemas']['SalaryComponentType']
export type AttendanceDriver = components['schemas']['AttendanceDriver']

export const COMPONENT_TYPE_LABEL: Record<SalaryComponentType, string> = {
  BASE: 'Gaji Pokok',
  ALLOWANCE: 'Tunjangan Tetap',
  ATTENDANCE_DRIVEN: 'Berbasis Kehadiran',
  DEDUCTION: 'Potongan',
}

export const DRIVER_LABEL: Record<AttendanceDriver, string> = {
  PRESENT_DAYS: 'Hari hadir',
  ABSENT_DAYS: 'Hari alpa',
  LATE_COUNT: 'Kali terlambat',
  LATE_MINUTES: 'Menit terlambat',
  EARLY_LEAVE_COUNT: 'Kali pulang cepat',
  LEAVE_DAYS: 'Hari izin',
  OFFICIAL_DUTY_DAYS: 'Hari dinas luar',
}

export const DRIVABLE_TYPES: SalaryComponentType[] = [
  'ATTENDANCE_DRIVEN',
  'DEDUCTION',
]
