import type { Browser, Page } from '@playwright/test'
import { accountPassword } from './accounts'
import { choosePerson, fill, pickDate, press, send } from './form'
import {
  chooseAction,
  chooseOption,
  findRow,
  isListed,
  rowOf,
} from './records'
import { openAs, openPage } from './session'
import { watch } from './watch'

export const CLASSROOM = 'VII-UJI'
export const SUBJECT = 'Matematika'
export const PUPILS = [
  { name: 'Siswa Uji 1', nis: '99991', role: 'PUPIL_1' },
  { name: 'Siswa Uji 2', nis: '99992', role: 'PUPIL_2' },
]

type Pupil = (typeof PUPILS)[number]

export async function addPupil(page: Page, pupil: Omit<Pupil, 'role'>) {
  const seen = watch(page)
  await openPage(page, 'academic', '/student/create', seen)
  await fill(page, {
    'Nama Lengkap': pupil.name,
    NIK: `3273${pupil.nis.padStart(12, '0')}`,
    'Tempat Lahir': 'Bandung',
  })
  await pickDate(page, 'Tanggal Lahir', new Date('2013-05-17'))
  await press(page, 'Lanjut')
  await fill(page, { 'NIS *': pupil.nis, NISN: `00${pupil.nis.padStart(8, '9')}` })
  await chooseOption(page, 'Tingkat', 'VII')
  await chooseOption(page, 'Kelas', CLASSROOM)
  for (const step of ['Alamat', 'Orang Tua', 'Ringkasan']) {
    await press(page, 'Lanjut')
    await page.getByRole('paragraph').filter({ hasText: step }).first().waitFor()
  }
  await press(page, 'Simpan Siswa')
  await page.waitForURL('**/student')
}

async function prepareClassroom(page: Page) {
  const seen = watch(page)
  const form = page.getByRole('dialog')
  await openPage(page, 'academic', '/academic/classroom', seen)
  if (!(await isListed(page, CLASSROOM, seen))) {
    await press(page, 'Tambah')
    await chooseOption(page, 'Tingkat', 'VII')
    await fill(form, { 'Nama Kelas': CLASSROOM })
    await chooseOption(page, 'Status *', 'Aktif')
    await send(form, 'Simpan')
  }
  await findRow(page, CLASSROOM, seen)
  if (await rowOf(page, CLASSROOM).getByText('Uji Otomatis Wali Kelas').count())
    return
  await chooseAction(page, CLASSROOM, 'Kelola kelas')
  await press(page, 'Kelola')
  await choosePerson(form, 'Pilih wali kelas', 'Uji Otomatis Wali Kelas')
  await send(form, 'Simpan')
}

async function prepareTeacher(page: Page) {
  const seen = watch(page)
  const form = page.getByRole('dialog')
  await openPage(page, 'academic', '/learning/teaching-assignment', seen)
  await chooseOption(page, 'Kelas', CLASSROOM)
  await seen.settled()
  if (await rowOf(page, SUBJECT).count()) return
  await press(page, 'Tambah')
  await choosePerson(form, 'Pilih Guru Pengampu', 'Uji Otomatis Guru')
  await choosePerson(form, 'Pilih Mata Pelajaran', SUBJECT)
  await form.getByRole('checkbox', { name: CLASSROOM }).click()
  await choosePerson(form, 'Pilih Semester', 'Ganjil')
  await send(form, 'Simpan')
}

async function preparePupils(page: Page) {
  const seen = watch(page)
  for (const pupil of PUPILS) {
    await openPage(page, 'academic', '/student', seen)
    if (!(await isListed(page, pupil.nis, seen))) await addPupil(page, pupil)
  }
}

export async function prepareSchool(browser: Browser) {
  const page = await openAs(browser, 'ACADEMIC_ADMIN', 'academic', '/')
  await prepareClassroom(page)
  await prepareTeacher(page)
  await preparePupils(page)
  await page.context().close()
}

export async function setPupilPassword(browser: Browser, pupil: Pupil) {
  const page = await openAs(browser, 'OPERATOR', 'admin', '/setting/user')
  await findRow(page, pupil.nis, watch(page))
  await chooseAction(page, pupil.nis, 'Ubah Akun')
  await fill(page, {
    'Kata Sandi Baru': accountPassword(),
    'Konfirmasi Kata Sandi Baru': accountPassword(),
  })
  await press(page, 'Simpan')
  await page.waitForURL('**/setting/user')
  await page.context().close()
}
