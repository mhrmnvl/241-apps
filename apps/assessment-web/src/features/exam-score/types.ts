import type { components } from '@mts241alikhlash/assessment-api'

export type ExamScoreDto = components['schemas']['ExamScoreDto']
export type ExamScoreGroup = components['schemas']['ExamScoreGroupDto']
export type ExamAdjustmentType = components['schemas']['ExamAdjustmentType']
export type ExamAdjustmentRow =
  components['schemas']['ExamScoreAdjustmentRowDto']
export type ExamAdjustments = components['schemas']['ExamScoreAdjustmentsDto']
export type ExamScoreAdjustmentInput =
  components['schemas']['ExamScoreAdjustmentInputRequest']

export interface ExamScore extends ExamScoreDto {
  absent?: boolean
  adjustedScore?: number | null
}

export interface ExamAdjustmentScope {
  classroomId: string
  subjectId: string
  semesterId: string
  examTitle: string
  eventName?: string
  examType?: ExamAdjustmentType
}

export interface ExamScoreQuery {
  page?: number
  limit?: number
  semesterId?: string
  gradeId?: string
  classroomId?: string
  subjectId?: string
}

export interface ExamScoreOption {
  value: string
  label: string
}
