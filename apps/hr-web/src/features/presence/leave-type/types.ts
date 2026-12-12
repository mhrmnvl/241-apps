import type { components } from '@mts241alikhlash/presence-api'

export type LeaveType = components['schemas']['LeaveTypeDto']
export type LeaveTreatment = components['schemas']['LeaveTreatment']
export type LeaveAppliesTo = components['schemas']['PresenceSubjectType']
export type CreateLeaveTypeInput = components['schemas']['CreateLeaveTypeInput']
export type UpdateLeaveTypeInput = components['schemas']['UpdateLeaveTypeInput']

export const TREATMENT_LABEL: Record<LeaveTreatment, string> = {
  ON_LEAVE: 'Izin / Cuti',
  OFFICIAL_DUTY: 'Dinas Luar',
}

export const APPLIES_TO_LABEL: Record<LeaveAppliesTo, string> = {
  EMPLOYEE: 'Pegawai',
  STUDENT: 'Siswa',
}
