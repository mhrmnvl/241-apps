import type { components } from '@mts241alikhlash/admission-api'
import type { AdmissionStatus, AdmissionType } from '../shared/types'

export type ApplicationSummaryDto =
  components['schemas']['ApplicationSummaryDto']
export type ApplicationReviewDto = components['schemas']['ApplicationReviewDto']
export type ApplicationDetailDto = components['schemas']['ApplicationDetailDto']
export type AdminRegisterApplicantRequest =
  components['schemas']['AdminRegisterApplicantRequest']
export type RegisteredApplicantDto =
  components['schemas']['RegisteredApplicantDto']
export type EnrollApplicantRequest =
  components['schemas']['EnrollApplicantRequest']
export type UpdateMyApplicationRequest =
  components['schemas']['UpdateMyApplicationRequest']
export type AdmissionAttachmentDto =
  components['schemas']['AdmissionAttachmentDto']
export type ActiveWaveDto = components['schemas']['ActiveWaveDto']

export interface ApplicationListQuery {
  search?: string
  status?: AdmissionStatus
  waveId?: string
  page?: number
  limit?: number
}

export interface RegisterApplicantPayload {
  fullName: string
  email: string
  phone?: string
  password: string
  passwordConfirm: string
  waveId: string
  admissionType: AdmissionType
  targetGradeId: string
}

export interface ApplicantCredentials {
  applicationId: string
  registrationNumber: string
  email: string
  password: string
}

export type ApplicationDialogKind =
  | 'revision'
  | 'reject'
  | 'accept'
  | 'enroll'
  | 'reject-doc'
  | 'reject-payment'
  | null
