import { expect, test } from '@playwright/test'
import { sessionOf } from '../src/accounts'
import { chooseOption, deleteRow, findRow, STAMP } from '../src/records'
import { openPage } from '../src/session'
import { watch } from '../src/watch'

test.use({ storageState: sessionOf('ADMISSION_ADMIN') })

test('the admission admin makes a wave for a school year', async ({ page }) => {
  const seen = watch(page)
  const name = `Gelombang Uji ${STAMP}`
  const form = page.getByRole('dialog', { name: 'Tambah Gelombang' })
  const calendar = page.getByRole('dialog', { name: 'Rentang Tanggal' })

  await openPage(page, 'admission', '/admin/waves', seen)
  await page.getByRole('button', { name: 'Tambah Gelombang' }).click()
  await form.getByRole('textbox', { name: 'Kode *' }).fill(`E2E${STAMP}`)
  await form.getByRole('textbox', { name: 'Nama Gelombang *' }).fill(name)
  await chooseOption(page, 'Tahun Ajaran *')
  await form.getByRole('button', { name: 'Rentang Tanggal' }).click()
  await calendar.getByRole('gridcell').getByRole('button').nth(10).click()
  await calendar.getByRole('gridcell').getByRole('button').nth(20).click()
  await expect(calendar).toBeHidden()
  await form
    .getByRole('textbox', { name: 'Biaya Pendaftaran *' })
    .fill('150000')
  await form.getByRole('checkbox', { name: 'Aktifkan gelombang' }).uncheck()
  await form.getByRole('button', { name: 'Simpan', exact: true }).click()
  await expect(form).toBeHidden()

  await findRow(page, name, seen)
  await deleteRow(page, name)
  expect(await seen.problems()).toEqual([])
})
