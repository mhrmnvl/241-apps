import type { components, operations } from '@mts241alikhlash/counseling-api'

export type StudentSearchItem = components['schemas']['StudentReferenceDto']
export type StudentContext = components['schemas']['StudentContextDto']
export type SemesterRef = components['schemas']['SemesterRef']
export type ClassroomRef = components['schemas']['ClassroomRef']
export type EmployeeRef = components['schemas']['EmployeeReferenceDto']
export type SchoolProfileRef = components['schemas']['SchoolProfileRef']
export type SearchStudentsQuery =
  operations['handle_search_students']['parameters']['query']
