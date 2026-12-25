import type { components } from '@mts241alikhlash/student-api'

export type StudentRef = components['schemas']['StudentOptionDto']

export interface StudentRefQuery {
  classroomId?: string
  semesterId?: string
  search?: string
  isActive?: boolean
}
