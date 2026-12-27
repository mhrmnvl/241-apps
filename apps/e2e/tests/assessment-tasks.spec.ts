import { expect, test } from '@playwright/test'
import { sessionOf } from '../src/accounts'
import {
  chooseAction,
  chooseOption,
  deleteRow,
  findRow,
  STAMP,
} from '../src/records'
import { openPage } from '../src/session'
import { watch } from '../src/watch'

const SUBJECT = 'Bahasa Indonesia'

test.use({ storageState: sessionOf('ACADEMIC_ADMIN') })

test('a class shows its students and takes a task', async ({ page }) => {
  const seen = watch(page)
  const name = `Tugas Uji ${STAMP}`
  const form = page.getByRole('dialog', { name: 'Tambah Tugas Sumatif' })

  await openPage(page, 'assessment', '/teaching', seen)
  await chooseOption(page, 'Tingkat', 'Tingkat 9')
  await chooseOption(page, 'Kelas', 'IX-A')
  await seen.settled()
  await chooseAction(page, SUBJECT, 'Buka')
  await expect(page.getByRole('row', { name: /Siswa Contoh/ })).toHaveCount(5)

  await page.getByRole('tab', { name: 'Penilaian' }).click()
  await page.getByRole('button', { name: 'Sumatif', exact: true }).click()
  await page.getByRole('button', { name: 'Tambah', exact: true }).click()
  await form.getByRole('textbox', { name: 'Nama Tugas' }).fill(name)
  await form.getByRole('button', { name: 'Simpan', exact: true }).click()
  await expect(form).toBeHidden()

  await findRow(page, name, seen)
  await deleteRow(page, name)
  expect(await seen.problems()).toEqual([])
})
