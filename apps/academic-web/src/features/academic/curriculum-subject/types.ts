import type { components } from '@mts241alikhlash/academic-api'

export type CurriculumSubject = components['schemas']['CurriculumSubjectDto']
export type CreateCurriculumSubjectPayload =
  components['schemas']['CreateCurriculumSubjectInput']
export type CurriculumSubjectChange =
  components['schemas']['CurriculumSubjectChange']
export type BulkUpdateCurriculumSubjectsResult =
  components['schemas']['BulkUpdateCurriculumSubjectsResultDto']
export type BulkCreateCurriculumSubjectsResult =
  components['schemas']['BulkCreateCurriculumSubjectsResultDto']
export type SubjectOption = components['schemas']['SubjectDto']

export type CurriculumSubjectField = 'hoursPerWeek' | 'passingScore'
