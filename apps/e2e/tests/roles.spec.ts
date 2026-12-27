import { expect, test } from '@playwright/test'
import { sessionOf } from '../src/accounts'
import { deleteRow, findRow, STAMP } from '../src/records'
import { openPage } from '../src/session'
import { address } from '../src/site'
import { watch } from '../src/watch'

test.use({ storageState: sessionOf('SYSTEM_ADMIN') })

test('a role is made with a permission and deleted', async ({ page }) => {
  const seen = watch(page)
  const name = `Peran Uji ${STAMP}`

  await openPage(page, 'admin', '/setting/role', seen)
  await page.getByRole('button', { name: 'Tambah Role' }).click()
  await page.getByRole('textbox', { name: 'Nama Role' }).fill(name)
  await page.getByRole('textbox', { name: 'Kode Role' }).fill(`E2E_${STAMP}`)
  await page
    .getByRole('checkbox', { name: 'subjects.read', exact: true })
    .check()
  await expect(page.getByText('Hak Akses - 1 Terpilih')).toBeVisible()
  await page.getByRole('button', { name: 'Simpan', exact: true }).click()
  await page.getByRole('button', { name: 'Ya, Simpan' }).click()
  await page.waitForURL(address('admin', '/setting/role'))

  await findRow(page, name, seen)
  await deleteRow(page, name)
  expect(await seen.problems()).toEqual([])
})
