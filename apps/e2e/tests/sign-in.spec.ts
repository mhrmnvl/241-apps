import { expect, test } from '@playwright/test'
import { accountPassword, loginOf, sessionOf } from '../src/accounts'
import { fillSignIn, signIn } from '../src/session'
import { address } from '../src/site'

const LOGIN = loginOf('EMPLOYEE')

test('a wrong password is refused with a clear message', async ({ page }) => {
  await page.goto(address('library', '/login'))
  await page.waitForURL(address('account', '/login?**'))
  await page.getByRole('textbox', { name: 'Username atau email' }).fill(LOGIN)
  await page.getByRole('textbox', { name: 'Kata sandi' }).fill('not-it-at-all')
  await page.getByRole('button', { name: 'Masuk', exact: true }).click()
  await expect(
    page.getByText('Username atau kata sandi salah.').first(),
  ).toBeVisible()
  await expect(page).toHaveURL(/dev-accounts/)
})

test('one sign-in opens the app and signing out closes it', async ({
  page,
}) => {
  await signIn(page, 'library', LOGIN, accountPassword())
  await page.getByRole('button', { name: /Uji Otomatis/ }).click()
  await expect(page.getByRole('menu')).toContainText('Pegawai')
  await page.getByRole('menuitem', { name: 'Keluar' }).click()
  const signInButton = page.getByRole('button', { name: 'Masuk', exact: true })
  await expect(signInButton).toBeVisible()

  await page.goto(address('account', '/profile'))
  await expect(signInButton).toBeVisible()
})

test('a link to a page still leads there after the sign-in', async ({
  page,
}) => {
  const path = '/catalog'
  await signIn(page, 'library', LOGIN, accountPassword(), path)
  await expect(page).toHaveURL(address('library', path))
})

test('a session that ends on a page leads back to that page', async ({
  page,
  context,
}) => {
  const path = '/catalog'
  await signIn(page, 'library', LOGIN, accountPassword(), path)
  await context.clearCookies()
  await page.route('**/library/titles?**', (route) =>
    route.fulfill({ status: 401, json: { code: 'UNAUTHORIZED' } }),
  )
  await page.locator('main').getByRole('searchbox').first().fill('Uji')

  await fillSignIn(page, 'library', LOGIN, accountPassword())
  await expect(page).toHaveURL(address('library', `${path}?search=Uji`))
})

for (const [app, role, tile] of [
  ['admission', 'ADMISSION_ADMIN', /^PPDB/],
  ['portal', 'PORTAL_ADMIN', /^Website Sekolah/],
] as const) {
  test.describe(`${app} in the launcher`, () => {
    test.use({ storageState: sessionOf(role) })

    test('opens the work pages and not the public front page', async ({
      page,
    }) => {
      await page.goto(address('account'))
      await page.getByRole('main').getByRole('link', { name: tile }).click()
      await expect(
        page.locator('[data-sidebar=content] a').first(),
      ).toBeVisible()
      expect(new URL(page.url()).origin).toBe(address(app, ''))
    })
  })
}

test.describe('signed in without access', () => {
  test.use({ storageState: sessionOf('EMPLOYEE') })

  test('an app outside the role stays closed', async ({ page }) => {
    await page.goto(address('finance', '/login'))
    await expect(
      page.getByText('Akun Anda belum punya akses ke Keuangan.'),
    ).toBeVisible()
    expect(new URL(page.url()).origin).toBe(address('account', ''))
  })
})
