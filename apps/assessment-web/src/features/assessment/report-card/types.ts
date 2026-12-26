import type { components } from '@mts241alikhlash/assessment-api'

export type ReportCardDto = components['schemas']['ReportCardDto']
export type ReportCardDetailDto = components['schemas']['ReportCardDetailDto']
export type ReportCardSubjectDto = components['schemas']['ReportCardSubjectDto']
export type ReportCardPersonalityDto =
  components['schemas']['PrintedPersonalityDto']
export type ReportCardExtracurricularDto =
  components['schemas']['PrintedExtracurricularDto']
export type ReportCardCocurricularDto =
  components['schemas']['PrintedCocurricularDto']
export type ReportCardAchievementDto =
  components['schemas']['PrintedAchievementDto']
export type MyLearningSummaryDto = components['schemas']['MyLearningSummaryDto']
export type ReportCardListMeta = components['schemas']['ReportCardListMeta']
export type ReportCardSummaryDto = components['schemas']['ReportCardSummaryDto']
export type BulkGenerateReportCardDto =
  components['schemas']['BulkGenerateReportCardDto']
export type PublishClassReportCardDto =
  components['schemas']['PublishClassReportCardDto']
export type UnpublishClassReportCardDto =
  components['schemas']['UnpublishClassReportCardDto']
export type BulkClassroomReportCardRequest =
  components['schemas']['BulkClassroomReportCardRequest']
export type GenerateReportCardRequest =
  components['schemas']['GenerateReportCardRequest']
export type UpdateReportCardRequest =
  components['schemas']['UpdateReportCardRequest']

export interface ReportCardRow extends ReportCardDto {
  no: number
}

export interface ReportCardScoreRow {
  subject: string
  type: string
  score: number | null
  weight: number
}

export interface ReportCardQueryParams {
  page?: number
  limit?: number
  semesterId?: string
  classroomId?: string
  classroomIds?: string[]
  studentId?: string
  isPublished?: boolean
}

export interface ReportCardListResult {
  data: ReportCardDto[]
  meta: ReportCardListMeta
}
