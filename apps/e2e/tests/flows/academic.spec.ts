import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import { sessionOf } from '../../src/accounts'
import { press, send, write } from '../../src/form'
import {
  chooseAction,
  chooseOption,
  deleteRow,
  findRow,
  rowOf,
  STAMP,
} from '../../src/records'
import { addPupil, CLASS_TO_GRADUATE, CLASS_TO_PROMOTE } from '../../src/school'
import { openPage } from '../../src/session'
import { watch } from '../../src/watch'

const SERIAL = String(Date.now()).slice(-6)

test.use({ storageState: sessionOf('ACADEMIC_ADMIN') })

async function removePupil(page: Page, nis: string) {
  const seen = watch(page)
  await openPage(page, 'academic', '/student', seen)
  await findRow(page, nis, seen)
  await deleteRow(page, nis)
}

test('a pupil is added, changed and moves up a class', async ({ page }) => {
  test.setTimeout(150_000)
  const seen = watch(page)
  const nis = `81${SERIAL}`
  const name = `Siswa Uji Naik ${STAMP}`
  const school = `SD Uji ${STAMP}`
  const form = page.getByRole('dialog')

  await openPage(page, 'academic', '/', seen)
  await addPupil(page, { name, nis }, CLASS_TO_PROMOTE)
  await findRow(page, nis, seen)
  await chooseAction(page, nis, 'Ubah')
  await write(form, 'Sekolah asal', school)
  await send(form, 'Simpan Perubahan')
  await chooseAction(page, nis, 'Ubah')
  await expect(form.getByLabel('Sekolah asal').first()).toHaveValue(school)
  await send(form, 'Batal')

  await openPage(page, 'academic', '/academic/semester/promotion', seen)
  await chooseOption(page, 'Kelas', CLASS_TO_PROMOTE)
  await expect(rowOf(page, nis)).toContainText(name)
  await expect(rowOf(page, nis)).toContainText(CLASS_TO_GRADUATE)
  await press(page, 'Proses Kenaikan')
  await press(form, 'Ya, Proses Sekarang')
  await expect(
    page.getByRole('dialog', { name: 'Kenaikan Kelas Berhasil' }),
  ).toContainText('1')
  await page.keyboard.press('Escape')
  await removePupil(page, nis)
  expect(await seen.problems()).toEqual([])
})

test('a pupil of the last class graduates', async ({ page }) => {
  test.setTimeout(150_000)
  const seen = watch(page)
  const nis = `91${SERIAL}`
  const name = `Siswa Uji Lulus ${STAMP}`

  await openPage(page, 'academic', '/', seen)
  await addPupil(page, { name, nis }, CLASS_TO_GRADUATE)
  await openPage(page, 'academic', '/academic/graduation', seen)
  await chooseOption(page, 'Kelas', CLASS_TO_GRADUATE)
  await expect(rowOf(page, nis)).toContainText('Lulus')
  await press(page, 'Atur')
  await press(page, 'Pilih Tanggal Lulus')
  await page.locator('[data-today]').click()
  await press(page, 'Selesai')
  await press(page, 'Proses Kelulusan')
  await send(page.getByRole('dialog'), 'Ya, Proses Sekarang')
  await openPage(page, 'academic', '/student/alumni', seen)
  await findRow(page, nis, seen)
  await expect(rowOf(page, nis)).toContainText(name)
  await deleteRow(page, nis)
  await removePupil(page, nis)
  expect(await seen.problems()).toEqual([])
})
