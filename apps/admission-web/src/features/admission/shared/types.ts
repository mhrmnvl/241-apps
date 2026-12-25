import type { components as AcademicComponents } from '@mts241alikhlash/academic-api'
import type { components as AdmissionComponents } from '@mts241alikhlash/admission-api'
import type { components as IdentityComponents } from '@mts241alikhlash/identity-api'

export type AdmissionStatus = AdmissionComponents['schemas']['AdmissionStatus']
export type AdmissionType = AdmissionComponents['schemas']['AdmissionType']
export type AdmissionDocumentStatus =
  AdmissionComponents['schemas']['AdmissionDocumentStatus']
export type AdmissionDocumentRequirement =
  AdmissionComponents['schemas']['AdmissionDocumentRequirement']
export type AdmissionPaymentStatus =
  AdmissionComponents['schemas']['AdmissionPaymentStatus']
export type AdmissionNotificationType =
  AdmissionComponents['schemas']['AdmissionNotificationType']
export type ApplicationDetailDto =
  AdmissionComponents['schemas']['ApplicationDetailDto']
export type MyApplicationDto =
  AdmissionComponents['schemas']['MyApplicationDto']
export type ApplicationReviewDto =
  AdmissionComponents['schemas']['ApplicationReviewDto']
export type WaveSummaryDto = AdmissionComponents['schemas']['WaveSummaryDto']
export type DocumentTypeSummaryDto =
  AdmissionComponents['schemas']['DocumentTypeSummaryDto']
export type BankAccountDto = AdmissionComponents['schemas']['BankAccountDto']
export type FormOptionsDto = AdmissionComponents['schemas']['FormOptionsDto']
export type AdmissionGradeDto =
  AdmissionComponents['schemas']['AdmissionGradeDto']
export type RegisteredApplicantDto =
  AdmissionComponents['schemas']['RegisteredApplicantDto']
export type PublicRegisterApplicantRequest =
  AdmissionComponents['schemas']['PublicRegisterApplicantRequest']
export type LandingPublishedDto =
  AdmissionComponents['schemas']['LandingPublishedDto']
export type LandingDraftOverviewDto =
  AdmissionComponents['schemas']['LandingDraftOverviewDto']
export type LandingImagePurpose =
  AdmissionComponents['schemas']['LandingImagePurpose']
export type LateDocumentStatusFilter =
  AdmissionComponents['schemas']['LateDocumentStatusFilter']

export type AcademicYearDto = AcademicComponents['schemas']['AcademicYearDto']
export type RegionNodeDto =
  IdentityComponents['schemas']['RegionNodeResponseDto']

export interface RegionCodes {
  provinceCode: string
  regencyCode: string
  districtCode: string
  villageCode: string
}

export interface PreviewableFile {
  id: string
  originalName: string
  mimeType?: string | null
  sizeBytes?: number | null
}
