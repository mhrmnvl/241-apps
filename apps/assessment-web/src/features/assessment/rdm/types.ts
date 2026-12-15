import type { components } from '@mts241alikhlash/assessment-api'

export type RdmKind = components['schemas']['RdmKind']
export type RdmAccountResponseDto =
  components['schemas']['RdmAccountResponseDto']
export type RdmCandidateItemDto = components['schemas']['RdmCandidateItemDto']
export type RdmCandidatesResponseDto =
  components['schemas']['RdmCandidatesResponseDto']
export type RdmFillResponseDto = components['schemas']['RdmFillResponseDto']
export type RdmFillSummaryDto = components['schemas']['RdmFillSummaryDto']
export type RdmImportPreviewDto = components['schemas']['RdmImportPreviewDto']
export type RdmImportResponseDto = components['schemas']['RdmImportResponseDto']
export type RdmPushBatchResponseDto =
  components['schemas']['RdmPushBatchResponseDto']
export type RdmPushDifferenceDto = components['schemas']['RdmPushDifferenceDto']
export type RdmPushResponseDto = components['schemas']['RdmPushResponseDto']
export type RdmPushStatus = components['schemas']['RdmPushStatus']
export type RdmPushStatusRowDto = components['schemas']['RdmPushStatusRowDto']
export type RdmPushStep = components['schemas']['RdmPushStep']
export type RdmSettingDto = components['schemas']['RdmSettingDto']
export type SaveRdmAccountRequest =
  components['schemas']['SaveRdmAccountRequest']
export type ReplaceRdmSettingRequest =
  components['schemas']['ReplaceRdmSettingRequest']

export interface RdmDownloadResult {
  fileName: string
  itemsNotIncluded: number
}
