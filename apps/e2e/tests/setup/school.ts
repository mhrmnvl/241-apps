import { expect, test as setup } from '@playwright/test'
import type { APIRequestContext, Browser, Page } from '@playwright/test'
import { accountPassword, sessionOf } from '../../src/accounts'
import {
  choosePerson,
  confirm,
  fill,
  pickDate,
  press,
  send,
} from '../../src/form'
import {
  chooseAction,
  chooseOption,
  findRow,
  isListed,
  rowOf,
  STAMP,
} from '../../src/records'
import {
  ACCOUNT_HOLDER,
  addPupil,
  CLASS_TO_GRADUATE,
  CLASS_TO_PROMOTE,
  CLASSROOM,
  EXAM_SUBJECT,
  gradeOf,
  NEXT_YEAR,
  PUPILS,
  SUBJECT,
  WAVE,
} from '../../src/school'
import type { Pupil } from '../../src/school'
import { openAs, openPage } from '../../src/session'
import { address } from '../../src/site'
import { watch } from '../../src/watch'

async function prepareClassrooms(page: Page) {
  const seen = watch(page)
  const form = page.getByRole('dialog')
  await openPage(page, 'academic', '/academic/classroom', seen)
  for (const classroom of [CLASSROOM, CLASS_TO_PROMOTE, CLASS_TO_GRADUATE]) {
    if (await isListed(page, classroom, seen)) continue
    await press(page, 'Tambah')
    await chooseOption(page, 'Tingkat', gradeOf(classroom))
    await fill(form, { 'Nama Kelas': classroom })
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

async function prepareNextYear(page: Page) {
  const seen = watch(page)
  const form = page.getByRole('dialog').first()
  const firstYear = NEXT_YEAR.slice(0, 4)
  await openPage(page, 'academic', '/academic/academic-year', seen)
  if (await rowOf(page, NEXT_YEAR).count()) return
  await press(page, 'Tambah')
  await fill(form, {
    'Nama Tahun Ajaran': NEXT_YEAR,
    'Tahun Dimulai': firstYear,
  })
  await form.getByRole('switch').click()
  await send(form, 'Simpan')

  await openPage(page, 'academic', '/academic/semester', seen)
  await press(page, 'Tambah')
  await chooseOption(page, 'Tahun Ajaran *', NEXT_YEAR)
  await chooseOption(page, 'Tipe Semester *', 'Ganjil')
  await pickDate(page, 'Tanggal Mulai', new Date(`${firstYear}-07-01`))
  await pickDate(page, 'Tanggal Selesai', new Date(`${firstYear}-12-31`))
  await send(form, 'Simpan')

  await openPage(page, 'academic', '/academic/semester/promotion', seen)
  await press(page, 'Salin Kelas')
  await confirm(page, 'Salin Kelas')
  await seen.settled()
}

async function prepareTeacher(page: Page) {
  const seen = watch(page)
  const form = page.getByRole('dialog')
  await openPage(page, 'academic', '/learning/teaching-assignment', seen)
  await chooseOption(page, 'Kelas', CLASSROOM)
  await seen.settled()
  for (const subject of [SUBJECT, EXAM_SUBJECT]) {
    if (await rowOf(page, subject).count()) continue
    await press(page, 'Tambah')
    await choosePerson(form, 'Pilih Guru Pengampu', 'Uji Otomatis Guru')
    await choosePerson(form, 'Pilih Mata Pelajaran', subject)
    await form.getByRole('checkbox', { name: CLASSROOM }).click()
    await choosePerson(form, 'Pilih Semester', 'Ganjil 2026/2027')
    await send(form, 'Simpan')
  }
}

async function prepareWave(browser: Browser) {
  const page = await openAs(
    browser,
    'ADMISSION_ADMIN',
    'admission',
    '/admin/waves',
  )
  const form = page.getByRole('dialog', { name: 'Tambah Gelombang' })
  if (!(await isListed(page, WAVE, watch(page)))) {
    const calendar = page.getByRole('dialog', { name: 'Rentang Tanggal' })
    const days = calendar.getByRole('gridcell').getByRole('button')
    await press(page, 'Tambah Gelombang')
    await fill(form, {
      'Kode *': `UJI${STAMP}`,
      'Nama Gelombang': WAVE,
      'Biaya Pendaftaran': '150000',
    })
    await chooseOption(page, 'Tahun Ajaran *')
    await press(form, 'Rentang Tanggal')
    await days.first().click()
    for (let month = 0; month < 12; month++) await press(calendar, 'Next page')
    await days.first().click()
    await send(form, 'Simpan')
  }
  await page.context().close()
}

async function prepareBankAccount(browser: Browser) {
  const page = await openAs(
    browser,
    'ADMISSION_ADMIN',
    'admission',
    '/admin/bank-accounts',
  )
  const form = page.getByRole('dialog')
  if (!(await isListed(page, ACCOUNT_HOLDER, watch(page)))) {
    await press(page, 'Tambah Rekening')
    await fill(form, {
      'Nama Bank': 'Bank Uji',
      'Nomor Rekening': '1234567890',
      'Atas Nama': ACCOUNT_HOLDER,
    })
    await send(form, 'Simpan')
  }
  await page.context().close()
}

async function preparePupils(page: Page) {
  const seen = watch(page)
  for (const pupil of PUPILS) {
    await openPage(page, 'academic', '/student', seen)
    if (!(await isListed(page, pupil.nis, seen))) await addPupil(page, pupil)
  }
}

async function prepareSchool(browser: Browser) {
  const page = await openAs(browser, 'ACADEMIC_ADMIN', 'academic', '/')
  await prepareClassrooms(page)
  await prepareNextYear(page)
  await prepareTeacher(page)
  await preparePupils(page)
  await page.context().close()
}

async function setPupilPassword(browser: Browser, pupil: Pupil) {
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

async function signedIn(request: APIRequestContext, login: string) {
  const answer = await request.post(address('account', '/sso/login'), {
    data: { login, password: accountPassword() },
    headers: { Origin: address('account', '') },
  })
  return answer.status() === 204
}

setup(
  'a classroom with a teacher and two students',
  async ({ browser, playwright }) => {
    setup.setTimeout(240_000)
    await prepareSchool(browser)
    await prepareWave(browser)
    await prepareBankAccount(browser)
    for (const pupil of PUPILS) {
      const request = await playwright.request.newContext()
      if (!(await signedIn(request, pupil.nis))) {
        await setPupilPassword(browser, pupil)
        expect(await signedIn(request, pupil.nis)).toBe(true)
      }
      await request.storageState({ path: sessionOf(pupil.session) })
      await request.dispose()
    }
  },
)
