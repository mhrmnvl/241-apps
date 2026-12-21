import type { components } from '@mts241alikhlash/assessment-api'

export type StudentScoreRosterAssessmentItem =
  components['schemas']['RosterAssessmentItemDto']
export type StudentScoreRosterItemDto =
  components['schemas']['StudentScoreRosterItemDto']
export type StudentScoreRosterResponse =
  components['schemas']['StudentScoreRosterDto']
export type BulkStudentScoreRecordPayload =
  components['schemas']['BulkStudentScoreRecordRequest']
export type BulkUpsertStudentScorePayload =
  components['schemas']['BulkUpsertStudentScoreRequest']
export type StudentScoreBulkResult =
  components['schemas']['StudentScoreBulkResultDto']
export type StudentScoreItem = components['schemas']['StudentScoreDto']

export interface StudentScoreRosterItem extends StudentScoreRosterItemDto {
  hadAdjustment?: boolean
  preservesOriginalScore?: boolean
}

export interface StudentNoteTarget {
  enrollmentId: string
  studentName: string
  nis: string
  note: string | null
}

export type SaveRosterResult =
  | { success: true }
  | { success: false; empty: true }
  | { success: false; error: string }
