import type { StudentWizardParent } from '../types'

export const STEPS = [
  { value: 1, title: 'Profil' },
  { value: 2, title: 'Akademik' },
  { value: 3, title: 'Alamat' },
  { value: 4, title: 'Orang Tua' },
  { value: 5, title: 'Ringkasan' },
]

export const PROFIL_FIELDS = [
  'name',
  'nik',
  'gender',
  'birthPlace',
  'birthDate',
  'email',
  'phone',
] as const

export const AKADEMIK_FIELDS = [
  'nis',
  'nisn',
  'gradeId',
  'classroomId',
] as const

export type FieldName =
  (typeof PROFIL_FIELDS)[number] | (typeof AKADEMIK_FIELDS)[number]

export function isValidParent(p: StudentWizardParent): boolean {
  return (
    p.name.trim() !== '' &&
    /^\d{16}$/.test(p.nik.trim()) &&
    p.birthPlace.trim() !== '' &&
    p.birthDate !== '' &&
    p.occupationId !== ''
  )
}
