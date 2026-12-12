import type { components } from '@mts241alikhlash/admission-api'
import type { RegionCodes } from '../shared/types'

export type MyApplicationDto = components['schemas']['MyApplicationDto']
export type ApplicationDetailDto = components['schemas']['ApplicationDetailDto']
export type ApplicationParentDto = components['schemas']['ApplicationParentDto']
export type ApplicationAchievementDto =
  components['schemas']['ApplicationAchievementDto']
export type ApplicationScholarshipDto =
  components['schemas']['ApplicationScholarshipDto']
export type AdmissionDocumentDto = components['schemas']['AdmissionDocumentDto']
export type AdmissionPaymentDto = components['schemas']['AdmissionPaymentDto']
export type DocumentTypeSummaryDto =
  components['schemas']['DocumentTypeSummaryDto']
export type DocumentTypeWithDueDateDto =
  components['schemas']['DocumentTypeWithDueDateDto']
export type NotificationDto = components['schemas']['NotificationDto']
export type AnnouncementDto = components['schemas']['AnnouncementDto']
export type ParentRelation = components['schemas']['ParentRelation']
export type UserGender = components['schemas']['UserGender']
export type UpdateMyApplicationRequest =
  components['schemas']['UpdateMyApplicationRequest']
export type UpdateApplicationParentRequest =
  components['schemas']['UpdateApplicationParentRequest']
export type UpdateApplicationAchievementRequest =
  components['schemas']['UpdateApplicationAchievementRequest']
export type UpdateApplicationScholarshipRequest =
  components['schemas']['UpdateApplicationScholarshipRequest']
export type AdmissionAttachmentDto =
  components['schemas']['AdmissionAttachmentDto']

export type FormDocumentType = DocumentTypeSummaryDto & {
  dueDate?: string | null
}

export type FormApplicationRecord = ApplicationDetailDto & {
  documentTypes: FormDocumentType[]
  waveIsFull: boolean
}

export interface PersonalForm {
  fullName: string
  nickname: string
  gender: string
  birthPlace: string
  birthDate: string
  nik: string
  nisn: string
  phone: string
  hobby: string
  aspiration: string
  financingSourceId: string
  disabilityTypeId: string
  specialNeedId: string
  religionId: string
  childOrder: string
  siblingCount: string
}

export type ParentForm = RegionCodes & {
  relation: ParentRelation
  name: string
  nik: string
  birthPlace: string
  birthDate: string
  phone: string
  occupationId: string
  educationId: string
  incomeRangeId: string
  lifeStatusId: string
  domicileId: string
  residenceId: string
  sameAddressAsStudent: boolean
  street: string
  rt: string
  rw: string
  postalCode: string
  isPrimary: boolean
}

export type AddressForm = RegionCodes & {
  street: string
  rt: string
  rw: string
  postalCode: string
  studentResidenceId: string
  travelDistanceId: string
  travelTimeId: string
  transportationId: string
}

export interface SchoolForm {
  previousSchoolName: string
  previousSchoolNpsn: string
  previousSchoolAddress: string
  graduationYear: string
}

export interface AchievementForm {
  year: string
  competitionName: string
  competitionFieldId: string
  organizer: string
  competitionLevelId: string
  rank: string
  fileId: string
  fileName: string
}

export interface ScholarshipForm {
  year: string
  categoryId: string
  scholarshipName: string
  providerName: string
  providerTypeId: string
  duration: string
  kipNumber: string
  amount: string
  fileId: string
  fileName: string
}

export interface PaymentForm {
  bankAccountId: string
  bankName: string
  senderAccountName: string
  transferDate: string
}

export interface PaymentProofPayload {
  bankName: string
  bankAccountId: string
  senderAccountName: string
  transferDate: string
}

export interface NotificationListResult {
  data: NotificationDto[]
  unreadCount: number
}

export interface ApplicationFormSource {
  fetchApplication: () => Promise<FormApplicationRecord | null>
  updateStep: (
    payload: UpdateMyApplicationRequest,
  ) => Promise<ApplicationDetailDto>
  uploadAttachment: (file: File) => Promise<{ id: string }>
  uploadDocument: (typeCode: string, file: File) => Promise<void>
  uploadPaymentProof: (
    payload: PaymentProofPayload,
    file: File,
  ) => Promise<void>
  submit: () => Promise<void>
}
