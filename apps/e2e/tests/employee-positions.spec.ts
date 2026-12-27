import { expect, test } from '@playwright/test'
import { sessionOf } from '../src/accounts'
import { chooseAction, chooseOption, findRow } from '../src/records'
import { openPage } from '../src/session'
import { watch } from '../src/watch'

const EMPLOYEE = 'Uji Otomatis Pustakawan'
const POSITION = 'Laboran'

test.use({ storageState: sessionOf('EMPLOYEE_ADMIN') })

test('an extra position is added and removed', async ({ page }) => {
  const seen = watch(page)
  const extra = page.getByRole('region', { name: 'Jabatan tambahan' })
  const remove = extra.getByRole('button', {
    name: `Hapus jabatan ${POSITION}`,
  })

  await openPage(page, 'employee', '/staff', seen)
  await findRow(page, EMPLOYEE, seen)
  await chooseAction(page, EMPLOYEE, 'Ubah Data')
  await chooseOption(page, 'Tambah jabatan', POSITION)
  await expect(remove).toBeVisible()
  await remove.click()
  await expect(extra.getByText('Belum ada jabatan tambahan.')).toBeVisible()
  expect(await seen.problems()).toEqual([])
})
