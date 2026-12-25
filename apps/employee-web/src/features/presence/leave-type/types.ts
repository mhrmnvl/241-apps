import { DAY_STATUS_LABEL } from '@/shared/presenceLabels'
import type { components } from '@mts241alikhlash/presence-api'

export type LeaveType = components['schemas']['LeaveTypeDto']
export type LeaveTreatment = components['schemas']['LeaveTreatment']
export type LeaveAppliesTo = components['schemas']['PresenceSubjectType']
export type CreateLeaveTypeInput = components['schemas']['CreateLeaveTypeInput']
export type UpdateLeaveTypeInput = components['schemas']['UpdateLeaveTypeInput']

export const TREATMENT_LABEL: Record<LeaveTreatment, string> = {
  ON_LEAVE: DAY_STATUS_LABEL.ON_LEAVE,
  OFFICIAL_DUTY: DAY_STATUS_LABEL.OFFICIAL_DUTY,
}

export const APPLIES_TO_LABEL: Record<LeaveAppliesTo, string> = {
  EMPLOYEE: 'Pegawai',
  STUDENT: 'Siswa',
}
