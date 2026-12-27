import { expect, test } from '@playwright/test'
import { sessionOf } from '../src/accounts'
import { chooseOption, deleteRow, findRow, STAMP } from '../src/records'
import { openPage } from '../src/session'
import { watch } from '../src/watch'

test.use({ storageState: sessionOf('EXAM_ADMIN') })

test('the exam admin makes an exam period', async ({ page }) => {
  const seen = watch(page)
  const name = `Istiqra Uji ${STAMP}`
  const form = page.getByRole('dialog', { name: 'Tambah Periode Ujian' })
  const calendar = page.getByRole('dialog', { name: 'Tanggal selesai' })

  await openPage(page, 'exam', '/exam/events', seen)
  await page.getByRole('button', { name: 'Tambah', exact: true }).click()
  await form.getByRole('textbox', { name: 'Nama kegiatan' }).fill(name)
  await chooseOption(page, 'Jenis ujian')
  await form.getByRole('button', { name: 'Tanggal selesai' }).click()
  await calendar.getByRole('button', { name: 'Next page' }).click()
  await calendar.getByRole('gridcell').getByRole('button').nth(20).click()
  await form.getByRole('button', { name: 'Simpan', exact: true }).click()
  await expect(form).toBeHidden()

  await findRow(page, name, seen)
  await deleteRow(page, name)
  expect(await seen.problems()).toEqual([])
})
