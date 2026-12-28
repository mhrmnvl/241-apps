import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import { address } from '../src/site'
import type { App } from '../src/site'
import { watch } from '../src/watch'

const FRONT_PAGES: { app: App; heading: RegExp; link: string }[] = [
  { app: 'portal', heading: /satu keseharian madrasah/, link: 'Daftar PPDB' },
  { app: 'admission', heading: /cerita barumu/, link: 'Mulai pendaftaran' },
  { app: 'games', heading: /241 Games/, link: 'Mulai Kotak Bernomor' },
]

for (const { app, heading, link } of FRONT_PAGES) {
  test(`${app} opens without an account`, async ({ page }) => {
    const seen = watch(page)
    await page.goto(address(app))
    await expect(
      page.getByRole('heading', { level: 1, name: heading }),
    ).toBeVisible()
    await expect(page.getByRole('link', { name: link }).first()).toBeVisible()
    await seen.settled()
    expect(await seen.problems()).toEqual([])
  })
}

async function expectFocusStaysInDialog(page: Page) {
  for (let step = 0; step < 8; step += 1) {
    await page.keyboard.press('Tab')
    const isInside = await page.evaluate(
      () =>
        document.activeElement === document.body ||
        document.activeElement?.closest('[role=dialog]') !== null,
    )
    expect(isInside).toBe(true)
  }
}

test('a game starts with a ready-made question pack', async ({ page }) => {
  const seen = watch(page)
  await page.goto(address('games', '/main/kotak-bernomor?packId=seed-mts-umum'))
  await page
    .getByRole('button', { name: 'Mulai Main di Papan Proyektor' })
    .click()
  await page
    .getByRole('button', { name: 'Buka kotak hadiah nomor 1', exact: true })
    .click()
  const box = page.getByRole('dialog', {
    name: /^Kotak #1( · Kartu Kejutan)?$/,
  })
  await expect(box).toBeFocused()
  await expectFocusStaysInDialog(page)
  await box.getByRole('button', { name: /^(Tutup \(Batal\)|Batal)$/ }).click()
  await expect(page.getByText('Sisa 14 dari 14 kotak')).toBeVisible()

  await page.getByRole('button', { name: 'Akhiri Sesi' }).click()
  await page
    .getByRole('alertdialog')
    .getByRole('button', { name: 'Akhiri Sesi' })
    .click()
  await expect(page.getByRole('alertdialog')).toHaveCount(0)
  await expect(
    page.getByRole('dialog', { name: 'Permainan Selesai!' }),
  ).toBeFocused()
  await expectFocusStaysInDialog(page)
  expect(await seen.problems()).toEqual([])
})
