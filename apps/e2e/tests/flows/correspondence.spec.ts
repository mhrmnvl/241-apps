import { expect, test } from '@playwright/test'
import { fill, press, send, write } from '../../src/form'
import {
  chooseAction,
  chooseOption,
  findRow,
  rowOf,
  STAMP,
} from '../../src/records'
import { openAs, openPage } from '../../src/session'
import { SEARCH_DELAY_MS, watch } from '../../src/watch'

const SIGNER = 'Kepala Uji'
const JOB = 'Kepala Madrasah'

test('an incoming letter is passed to a teacher, who finishes it', async ({
  browser,
}) => {
  const subject = `Uji Surat Masuk ${STAMP}`
  const order = `Mohon ditindaklanjuti ${STAMP}`
  const page = await openAs(browser, 'OPERATOR', 'correspondence', '/incoming')
  const seen = watch(page)
  const form = page.getByRole('dialog')

  await press(page, 'Tambah')
  await fill(form, {
    'Nomor Surat Asal': `UJI/${STAMP}/2026`,
    'Perihal Surat': subject,
  })
  await write(form, 'Pengirim', 'Instansi Uji')
  await press(form, 'Simpan')
  await expect(form).toBeHidden()
  await findRow(page, subject, seen)
  await chooseAction(page, subject, 'Detail')

  await press(page, 'Tambah Disposisi')
  await form.getByRole('searchbox').fill('Uji Otomatis Guru')
  await seen.settled(SEARCH_DELAY_MS)
  await press(form, 'Pilih')
  await fill(form, { 'Instruksi Disposisi': order })
  await press(form, 'Simpan')
  await expect(form).toBeHidden()
  await expect(page.getByText(order)).toBeVisible()

  const teacher = await openAs(
    browser,
    'TEACHER',
    'correspondence',
    '/my-dispositions',
  )
  await expect(rowOf(teacher, order)).toContainText('Menunggu')
  await chooseAction(teacher, order, 'Ubah Status')
  await chooseOption(teacher, 'Status Disposisi', 'Selesai')
  await send(teacher.getByRole('dialog'), 'Simpan Status')
  await expect(rowOf(teacher, order)).toContainText('Selesai')
  expect(await seen.problems()).toEqual([])
})

test('an outgoing letter gets a number and is cancelled', async ({
  browser,
}) => {
  const subject = `Uji Surat Keluar ${STAMP}`
  const page = await openAs(browser, 'OPERATOR', 'correspondence', '/settings')
  const seen = watch(page)
  const form = page.getByRole('dialog')

  await page.getByRole('tab', { name: 'Penandatangan' }).click()
  await page.getByRole('row').nth(1).waitFor()
  if (await page.getByText('Belum ada penandatangan').first().isVisible()) {
    await press(page, 'Tambah')
    await fill(form, { 'Nama Lengkap & Gelar': SIGNER, 'Jabatan Tampil': JOB })
    await send(form, 'Simpan')
  }

  await openPage(page, 'correspondence', '/outgoing/new', seen)
  const editor = page.getByRole('main')
  await editor.getByRole('combobox').first().click()
  await page.getByRole('option', { name: 'Pemberitahuan Umum' }).click()
  await editor.getByRole('textbox').nth(2).fill(subject)
  await expect(
    editor.getByRole('combobox').filter({ hasText: SIGNER }),
  ).toBeVisible()
  await press(page, 'Simpan & Terbitkan')
  await seen.settled()
  await openPage(page, 'correspondence', '/outgoing', seen)
  await findRow(page, subject, seen)
  await expect(rowOf(page, subject)).toContainText('Terbit')
  await chooseAction(page, subject, 'Batalkan')
  await write(form, 'Alasan Pembatalan', subject)
  await send(form, 'Batalkan Surat')
  await expect(rowOf(page, subject)).toContainText('Dibatalkan')
})
