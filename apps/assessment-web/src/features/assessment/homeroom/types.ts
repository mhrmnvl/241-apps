import type { components } from '@mts241alikhlash/assessment-api'

export type SupervisedClassroom = components['schemas']['SupervisedClassroom']
export type PredicateLetter = components['schemas']['PredicateLetter']
export type PromotionStatus = components['schemas']['PromotionStatus']
export type HomeroomDataDto = components['schemas']['HomeroomDataDto']
export type HomeroomStudentDto = components['schemas']['HomeroomStudentDto']
export type HomeroomStudentInput = components['schemas']['HomeroomStudentInput']
export type HomeroomExtracurricularDto =
  components['schemas']['HomeroomExtracurricularDto']
export type HomeroomCocurricularDto =
  components['schemas']['HomeroomCocurricularDto']
export type HomeroomAchievementDto =
  components['schemas']['HomeroomAchievementDto']
export type LedgerDto = components['schemas']['LedgerDto']
export type LedgerSubjectDto = components['schemas']['LedgerSubjectDto']
export type LedgerStudentDto = components['schemas']['LedgerStudentDto']
export type ReportCardPrintDataDto =
  components['schemas']['ReportCardPrintDataDto']
export type StudentPersonalDataDto =
  components['schemas']['StudentPersonalDataDto']

export interface StudentSubjectScore {
  subjectId: string
  name: string
  score: number | null
  predicate: string | null
  isComplete: boolean | null
  group: string | null
}

export interface HomeroomStudentRow extends HomeroomStudentDto {
  no: number
  classroomId: string
  classroomCode: string
}

export interface LedgerRow extends LedgerStudentDto {
  no: number
}

export interface StudentScoreSummary {
  total: number
  average: number | null
  rank: number | null
}

export const toHomeroomStudentInput = (
  student: HomeroomStudentDto,
): HomeroomStudentInput => ({
  enrollmentId: student.enrollmentId,
  extracurriculars: student.extracurriculars,
  worshipConduct: student.worshipConduct ?? null,
  moralConduct: student.moralConduct ?? null,
  diligence: student.diligence ?? null,
  discipline: student.discipline ?? null,
  neatness: student.neatness ?? null,
  cleanliness: student.cleanliness ?? null,
  sickDays: student.sickDays,
  excusedDays: student.excusedDays,
  absentDays: student.absentDays,
  homeroomNote: student.homeroomNote ?? null,
  cocurricularNote: student.cocurricularNote ?? null,
  promotionStatus: student.promotionStatus ?? null,
  promotionTarget: student.promotionTarget ?? null,
})
