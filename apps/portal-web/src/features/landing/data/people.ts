export type PersonGroup = 'Pimpinan' | 'Guru' | 'Tenaga kependidikan'

export interface Person {
  id: string
  name: string
  role: string
  group: PersonGroup | null
  message: string | null
}

export const PERSON_GROUPS: PersonGroup[] = [
  'Pimpinan',
  'Guru',
  'Tenaga kependidikan',
]
