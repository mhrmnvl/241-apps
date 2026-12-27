import { expect, test } from '@playwright/test'
import { sessionOf } from '../src/accounts'
import { chooseAction, chooseOption, rowOf, STAMP } from '../src/records'
import { openPage } from '../src/session'
import { watch } from '../src/watch'

const NAME = 'Istiqra Uji'

test.use({ storageState: sessionOf('EXAM_ADMIN') })

test('the exam admin makes and changes an exam period', async ({ page }) => {
  const seen = watch(page)
  const form = page.getByRole('dialog', { name: /(Tambah|Ubah) Periode Ujian/ })
  const calendar = page.getByRole('dialog', { name: 'Tanggal selesai' })

  await openPage(page, 'exam', '/exam/events', seen)
  if ((await rowOf(page, NAME).count()) > 0) {
    await chooseAction(page, NAME, 'Ubah')
  } else {
    await page.getByRole('button', { name: 'Tambah', exact: true }).click()
    await chooseOption(page, 'Jenis ujian')
    await form.getByRole('button', { name: 'Tanggal selesai' }).click()
    await calendar.getByRole('button', { name: 'Next page' }).click()
    await calendar.getByRole('gridcell').getByRole('button').nth(20).click()
  }
  await form
    .getByRole('textbox', { name: 'Nama kegiatan' })
    .fill(`${NAME} ${STAMP}`)
  await form.getByRole('button', { name: 'Simpan' }).click()
  await expect(form).toBeHidden()

  await expect(rowOf(page, `${NAME} ${STAMP}`)).toBeVisible()
  expect(await seen.problems()).toEqual([])
})
