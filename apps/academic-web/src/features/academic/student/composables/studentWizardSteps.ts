import { nikSchema } from '@mts241alikhlash/web-shared/utils/fields'
import type { StudentWizardParent } from '../types'

export const STEPS = [
  { value: 1, title: 'Profil' },
  { value: 2, title: 'Akademik' },
  { value: 3, title: 'Alamat' },
  { value: 4, title: 'Orang Tua' },
  { value: 5, title: 'Ringkasan' },
]

export const PROFILE_FIELDS = [
  'name',
  'nik',
  'gender',
  'birthPlace',
  'birthDate',
  'email',
  'phone',
] as const

export const ACADEMIC_FIELDS = [
  'nis',
  'nisn',
  'gradeId',
  'classroomId',
] as const

export type FieldName =
  (typeof PROFILE_FIELDS)[number] | (typeof ACADEMIC_FIELDS)[number]

export function isValidParent(p: StudentWizardParent): boolean {
  return (
    p.name.trim() !== '' &&
    nikSchema.safeParse(p.nik).success &&
    p.birthPlace.trim() !== '' &&
    p.birthDate !== '' &&
    p.occupationId !== ''
  )
}
