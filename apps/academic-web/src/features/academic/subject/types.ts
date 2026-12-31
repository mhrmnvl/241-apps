import type { components as AcademicComponents } from '@mts241alikhlash/academic-api'
import type { components as StudentComponents } from '@mts241alikhlash/student-api'

export type Subject = AcademicComponents['schemas']['SubjectDto']
export type SubjectRecord = AcademicComponents['schemas']['SubjectRecordDto']
export type CreateSubjectPayload =
  AcademicComponents['schemas']['CreateSubjectInput']
export type UpdateSubjectPayload =
  AcademicComponents['schemas']['UpdateSubjectInput']
export type SubjectGroup = AcademicComponents['schemas']['SubjectGroupDto']
export type SubjectOrder =
  AcademicComponents['schemas']['SaveSubjectOrderRequest']
export type MyClassroom = StudentComponents['schemas']['MyClassroomDto']
export type MySubjectAssignment =
  StudentComponents['schemas']['ContextTeachingAssignment']
