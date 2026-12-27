import { expect, test } from '@playwright/test'
import { sessionOf } from '../src/accounts'
import { openPage } from '../src/session'
import { address } from '../src/site'
import { watch } from '../src/watch'

const PROFILE = {
  'Nama Resmi': 'Madrasah Contoh 241',
  'Nama Singkat': 'Contoh 241',
  NSM: '121232040999',
  NPSN: '69999241',
  NPWP: '0999999990999000',
  Telepon: '0220000241',
  Email: 'contoh@example.org',
  Website: 'https://example.org',
}

test.use({ storageState: sessionOf('SYSTEM_ADMIN') })

test('the school profile is filled in and shown', async ({ page }) => {
  const seen = watch(page)
  await openPage(page, 'admin', '/school-unit', seen)
  await page.getByRole('button', { name: 'Ubah Data' }).click()
  await expect(page.getByText('Langkah 1 dari 3')).toBeVisible()
  await seen.settled()
  for (const [label, value] of Object.entries(PROFILE))
    await page.getByRole('textbox', { name: `${label} *` }).fill(value)
  await page.getByRole('button', { name: 'Simpan & Lanjutkan' }).click()
  await expect(page.getByText('Langkah 2 dari 3')).toBeVisible()

  await page.goto(address('admin', '/school-unit'))
  await expect(page.getByText(PROFILE['Nama Resmi']).first()).toBeVisible()
  await expect(page.getByText(PROFILE.NPSN).first()).toBeVisible()
  expect(await seen.problems()).toEqual([])
})
