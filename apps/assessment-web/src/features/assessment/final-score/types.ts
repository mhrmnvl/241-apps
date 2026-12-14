import type { components } from '@mts241alikhlash/assessment-api'

export type SupervisedClassroom = components['schemas']['SupervisedClassroom']
export type ClassFinalScoresDto = components['schemas']['ClassFinalScoresDto']
export type FinalScoreSubjectDto = components['schemas']['FinalScoreSubjectDto']
export type FinalScoreStudentDto = components['schemas']['FinalScoreStudentDto']
export type FinalScoreItemDto = components['schemas']['FinalScoreItemDto']
export type ManualScoreInput = components['schemas']['ManualScoreInput']
export type SubjectFinalScorePrintDto =
  components['schemas']['SubjectFinalScorePrintDto']
export type ScoreSubmissionResultDto =
  components['schemas']['ScoreSubmissionResultDto']

export interface FinalScoreStudentRow extends FinalScoreStudentDto {
  no: number
}
