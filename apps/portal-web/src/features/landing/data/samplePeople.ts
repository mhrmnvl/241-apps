import type { StoryItem } from '../types'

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

const PENDING_MESSAGE = 'Pesan singkat untuk siswa akan ditulis di sini.'

export const SAMPLE_LEADERS: Person[] = [
  {
    id: 'sample-principal',
    name: 'Nama kepala madrasah',
    role: 'Kepala madrasah',
    group: 'Pimpinan',
    message: PENDING_MESSAGE,
  },
  {
    id: 'sample-vice-principal',
    name: 'Nama wakil kepala',
    role: 'Wakil kepala kurikulum',
    group: 'Pimpinan',
    message: PENDING_MESSAGE,
  },
]

const STAFF: Pick<Person, 'role' | 'group'>[] = [
  { role: "Guru Al-Qur'an Hadis", group: 'Guru' },
  { role: 'Guru Matematika', group: 'Guru' },
  { role: 'Guru IPA', group: 'Guru' },
  { role: 'Guru Bahasa Arab', group: 'Guru' },
  { role: 'Guru Bahasa Indonesia', group: 'Guru' },
  { role: 'Guru PJOK', group: 'Guru' },
  { role: 'Tata usaha', group: 'Tenaga kependidikan' },
  { role: 'Pustakawan', group: 'Tenaga kependidikan' },
]

export const SAMPLE_STAFF = STAFF.map((person, index): Person => ({
  ...person,
  id: `sample-staff-${index}`,
  name: person.group === 'Guru' ? 'Nama guru' : 'Nama pegawai',
  message: PENDING_MESSAGE,
}))

export const SAMPLE_STORIES = (
  [
    {
      kind: 'STUDENT',
      body: 'Di sini siswa akan bercerita tentang hari pertamanya, teman barunya, dan pelajaran yang paling ditunggu.',
      name: 'Nama siswa',
      detail: 'Kelas VIII',
    },
    {
      kind: 'PARENT',
      body: 'Di sini orang tua akan bercerita tentang kebiasaan baik yang terbawa sampai ke rumah.',
      name: 'Nama orang tua',
      detail: 'Orang tua siswa kelas VII',
    },
    {
      kind: 'ALUMNI',
      body: 'Di sini alumni akan bercerita tentang bekal dari madrasah yang masih dipakai sampai sekarang.',
      name: 'Nama alumni',
      detail: 'Tahun lulus dan kegiatan sekarang',
    },
  ] as const
).map((story): StoryItem => ({ ...story, id: story.kind, publishedAt: '' }))

export interface Organization {
  name: string
  text: string
}

export const SAMPLE_ORGANIZATIONS: Organization[] = [
  {
    name: 'Rijaalul Ghad',
    text: 'Susunan pengurus dan program organisasi siswa putra akan ditulis di sini.',
  },
  {
    name: 'Ummahatul Ghad',
    text: 'Susunan pengurus dan program organisasi siswa putri akan ditulis di sini.',
  },
  {
    name: 'Komite madrasah',
    text: 'Peran komite dan cara orang tua ikut terlibat akan ditulis di sini.',
  },
  {
    name: 'Ikatan alumni',
    text: 'Kabar alumni dan cara bergabung akan ditulis di sini.',
  },
]
