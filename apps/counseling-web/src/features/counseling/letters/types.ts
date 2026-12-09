import type { components, operations } from '@mts241alikhlash/counseling-api'

export type LetterSummary = components['schemas']['LetterSummaryDto']
export type LetterDetail = components['schemas']['LetterDetailDto']
export type LetterDetails = components['schemas']['LetterDetailsDto']
export type LetterType = components['schemas']['LetterType']
export type LetterStatus = components['schemas']['LetterStatus']
export type LetterSortBy = components['schemas']['LetterSortBy']
export type LetterSubjectKind = components['schemas']['LetterSubjectKind']
export type LetterSubject = components['schemas']['LetterSubjectDto']
export type LetterSubjectInput = components['schemas']['LetterSubjectInput']
export type LetterAttachment = components['schemas']['LetterAttachmentDto']
export type LetterSignerSnapshot =
  components['schemas']['LetterSignerSnapshotDto']
export type Letterhead = components['schemas']['LetterheadDto']
export type CreateLetterInput = components['schemas']['CreateLetterInput']
export type UpdateLetterInput = components['schemas']['UpdateLetterInput']
export type VoidLetterInput = components['schemas']['VoidLetterInput']
export type LinkEvidenceInput = components['schemas']['LinkEvidenceInput']
export type UpdateLetterAttachmentInput =
  components['schemas']['UpdateLetterAttachmentInput']
export type ListLettersQuery =
  operations['handle_list_letters']['parameters']['query']
export type ActivityItem =
  components['schemas']['PaginatedResponse_ActivityDto']['data'][number]
export type ActivityDetail =
  components['schemas']['ApiResponse_ActivityDetailDto']['data']

export interface UploadLetterAttachmentInput {
  file: File
  label?: string
  includeInPrint?: boolean
  sortOrder?: number
}

export interface DispensationSubjectDraft {
  studentId: string
  name: string
  classOrRole: string
  institution: string
}
