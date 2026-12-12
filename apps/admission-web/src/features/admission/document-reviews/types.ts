import type { components } from '@mts241alikhlash/admission-api'

export type DocumentReviewTab = components['schemas']['DocumentReviewTab']
export type DocumentReviewRowDto = components['schemas']['DocumentReviewRowDto']
export type DocumentReviewMetaDto =
  components['schemas']['DocumentReviewMetaDto']
export type DocumentReviewCountsDto =
  components['schemas']['DocumentReviewCountsDto']
export type DocumentReviewDto = components['schemas']['DocumentReviewDto']
export type ReviewDocumentSlotDto =
  components['schemas']['ReviewDocumentSlotDto']
export type ReviewDocumentDto = components['schemas']['ReviewDocumentDto']
export type ReviewFileDto = components['schemas']['ReviewFileDto']
export type SaveDocumentDecisionRequest =
  components['schemas']['SaveDocumentDecisionRequest']
export type SaveDocumentDecisionStatus =
  components['schemas']['SaveDocumentDecisionStatus']
export type SendDocumentReviewRequest =
  components['schemas']['SendDocumentReviewRequest']
export type DocumentReviewSendDto =
  components['schemas']['DocumentReviewSendDto']

export interface DocumentReviewQueueQuery {
  tab?: DocumentReviewTab
  search?: string
  waveId?: string
  page?: number
  limit?: number
}
