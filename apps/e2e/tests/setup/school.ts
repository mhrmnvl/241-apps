import { expect, test as setup } from '@playwright/test'
import type { APIRequestContext, Browser, Page } from '@playwright/test'
import { accountPassword, sessionOf } from '../../src/accounts'
import { choosePerson, fill, press, send } from '../../src/form'
import {
  chooseAction,
  chooseOption,
  findRow,
  isListed,
  rowOf,
} from '../../src/records'
import {
  addPupil,
  CLASSROOM,
  EXAM_SUBJECT,
  PUPILS,
  SUBJECT,
} from '../../src/school'
import type { Pupil } from '../../src/school'
import { openAs, openPage } from '../../src/session'
import { address } from '../../src/site'
import { watch } from '../../src/watch'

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
  for (const subject of [SUBJECT, EXAM_SUBJECT]) {
    if (await rowOf(page, subject).count()) continue
    await press(page, 'Tambah')
    await choosePerson(form, 'Pilih Guru Pengampu', 'Uji Otomatis Guru')
    await choosePerson(form, 'Pilih Mata Pelajaran', subject)
    await form.getByRole('checkbox', { name: CLASSROOM }).click()
    await choosePerson(form, 'Pilih Semester', 'Ganjil')
    await send(form, 'Simpan')
  }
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
  await prepareClassroom(page)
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
