import { expect, test } from '@playwright/test'
import { sessionOf } from '../../src/accounts'
import { choosePerson, confirm, fill, press, send } from '../../src/form'
import {
  chooseAction,
  chooseOption,
  deleteRow,
  findRow,
  rowOf,
  STAMP,
} from '../../src/records'
import { openPage } from '../../src/session'
import { watch } from '../../src/watch'

const STUDENT = 'Siswa Contoh 801'

test.use({ storageState: sessionOf('COUNSELOR') })

test('a violation and a late arrival are recorded', async ({ page }) => {
  const seen = watch(page)
  const form = page.getByRole('dialog')
  const summary = `Uji Pelanggaran ${STAMP}`
  const reason = `Uji Kesiangan ${STAMP}`

  await openPage(page, 'counseling', '/incidents', seen)
  await press(page, 'Catat Pelanggaran')
  await choosePerson(page, 'Pilih siswa', STUDENT)
  await fill(form, {
    'Poin Pelanggaran': '5',
    'Ringkasan Pelanggaran': summary,
  })
  await send(form, 'Simpan')
  await findRow(page, summary, seen)
  await expect(rowOf(page, summary)).toContainText(STUDENT)

  await press(page, 'Catat Kesiangan')
  await choosePerson(page, 'Pilih siswa', STUDENT)
  await fill(form, { 'Alasan Kesiangan': reason })
  await send(form, 'Simpan')
  await page.getByRole('tab', { name: 'Rekap Kesiangan' }).click()
  await findRow(page, reason, seen)
  await deleteRow(page, reason)
  await page.getByRole('tab', { name: 'Pelanggaran', exact: true }).click()
  await findRow(page, summary, seen)
  await deleteRow(page, summary)
  expect(await seen.problems()).toEqual([])
})

test('a case is opened, gets a session and is closed', async ({ page }) => {
  const seen = watch(page)
  const form = page.getByRole('dialog')
  const title = `Uji Kasus ${STAMP}`

  await openPage(page, 'counseling', '/cases', seen)
  await press(page, 'Buka Kasus')
  await choosePerson(page, 'Pilih siswa', STUDENT)
  await fill(form, { 'Judul Kasus': title })
  await send(form, 'Simpan')
  await findRow(page, title, seen)
  await chooseAction(page, title, 'Detail')
  await page.getByRole('tab', { name: /Catatan Sesi/ }).click()
  await press(page, 'Tambah Sesi')
  await fill(form, { 'Catatan Konseling Rahasia': `Uji sesi ${STAMP}` })
  await send(form, 'Simpan')
  await expect(page.getByText(`Uji sesi ${STAMP}`)).toBeVisible()

  await press(page, 'Ubah Kasus')
  await chooseOption(page, 'Status Kasus', 'Selesai')
  await send(form, 'Simpan')
  await openPage(page, 'counseling', '/cases', seen)
  await findRow(page, title, seen)
  await expect(rowOf(page, title)).toContainText('1 sesi')
  await expect(rowOf(page, title)).toContainText('Selesai')
  await deleteRow(page, title)
  expect(await seen.problems()).toEqual([])
})

test('a student leaves with a pass and comes back', async ({ page }) => {
  const seen = watch(page)
  const form = page.getByRole('dialog')
  const reason = `Uji Izin ${STAMP}`

  await openPage(page, 'counseling', '/gate-passes', seen)
  await press(page, 'Catat Izin')
  await choosePerson(page, 'Pilih siswa', STUDENT)
  await fill(form, { 'Alasan Izin': reason })
  await send(form, 'Simpan')
  await expect(rowOf(page, reason)).toContainText('Di Luar')
  await rowOf(page, reason)
    .getByRole('button', { name: 'Tandai Kembali' })
    .click()
  await send(form, 'Simpan Kepulangan')
  await expect(rowOf(page, reason)).toContainText('Sudah Kembali')
  await deleteRow(page, reason)
  expect(await seen.problems()).toEqual([])
})

test('a letter to the parents gets a number and is cancelled', async ({
  page,
}) => {
  const seen = watch(page)
  const subject = `Uji Panggilan ${STAMP}`

  await openPage(page, 'counseling', '/letters/create', seen)
  await choosePerson(page, 'Pilih siswa', STUDENT)
  await fill(page, { 'Perihal Surat': subject })
  await press(page, 'Simpan Draf Surat')
  await expect(
    page.getByRole('heading', { name: subject }).first(),
  ).toBeVisible()
  await press(page, 'Terbitkan Surat')
  await confirm(page, 'Ya, Terbitkan')
  await expect(page.getByRole('heading', { name: /^\d{3}\/MTs/ })).toBeVisible()

  await press(page, 'Batalkan')
  const form = page.getByRole('dialog')
  await fill(form, { 'Alasan Pembatalan': 'Uji otomatis' })
  await send(form, 'Batalkan Surat')
  await openPage(page, 'counseling', '/letters', seen)
  await expect(rowOf(page, subject)).toContainText('Dibatalkan')
  expect(await seen.problems()).toEqual([])
})
