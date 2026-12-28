import type { Page } from '@playwright/test'
import { fill, pickDate, press } from './form'
import { chooseOption } from './records'
import { openPage } from './session'
import { watch } from './watch'

export const CLASSROOM = 'VII-UJI'
export const NEXT_YEAR = '2027/2028'
export const CLASS_TO_PROMOTE = 'VIII-UJI'
export const CLASS_TO_GRADUATE = 'IX-UJI'
export const SUBJECT = 'Matematika'
export const EXAM_SUBJECT = 'Fikih'
export const WAVE = 'Gelombang Uji Tetap'
export const ACCOUNT_HOLDER = 'Rekening Uji Tetap'

export interface Pupil {
  name: string
  nis: string
  session: string
}

export const PUPILS: [Pupil, Pupil] = [
  { name: 'Siswa Uji 1', nis: '99991', session: 'PUPIL_1' },
  { name: 'Siswa Uji 2', nis: '99992', session: 'PUPIL_2' },
]

export function gradeOf(classroom: string): string {
  return classroom.replace('-UJI', '')
}

export async function addPupil(
  page: Page,
  pupil: Omit<Pupil, 'session'>,
  classroom = CLASSROOM,
) {
  const seen = watch(page)
  await openPage(page, 'academic', '/student/create', seen)
  await fill(page, {
    'Nama Lengkap': pupil.name,
    NIK: `3273${pupil.nis.padStart(12, '0')}`,
    'Tempat Lahir': 'Bandung',
  })
  await pickDate(page, 'Tanggal Lahir', new Date('2013-05-17'))
  await press(page, 'Lanjut')
  await fill(page, {
    'NIS *': pupil.nis,
    NISN: `00${pupil.nis.padStart(8, '9')}`,
  })
  await chooseOption(page, 'Tingkat', gradeOf(classroom))
  await chooseOption(page, 'Kelas', classroom)
  for (const step of ['Alamat', 'Orang Tua', 'Ringkasan']) {
    await press(page, 'Lanjut')
    await page
      .getByRole('paragraph')
      .filter({ hasText: step })
      .first()
      .waitFor()
  }
  await press(page, 'Simpan Siswa')
  await page.waitForURL('**/student')
}
