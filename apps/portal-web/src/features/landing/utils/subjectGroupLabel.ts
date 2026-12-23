import type { SchoolAcademicSubjectGroup } from '../types'

export function subjectGroupLabel(group: SchoolAcademicSubjectGroup): string {
  return group.label ?? 'Umum & Utama'
}
