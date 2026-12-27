import type { Page } from '@playwright/test'
import { address } from './site'
import type { App } from './site'
import type { Watch } from './watch'

const PUBLIC_SIGN_IN = 'admission'

async function arriveInside(page: Page, app: App) {
  await page.waitForURL(
    ({ origin, pathname }) =>
      origin === address(app, '') && !/^\/(login|oauth)/.test(pathname),
  )
}

export async function signIn(
  page: Page,
  app: App,
  login: string,
  password: string,
) {
  await page.goto(address(app, '/login'))
  await page.waitForURL(address('account', '/login?**'))
  await page.getByRole('textbox', { name: 'Username atau email' }).fill(login)
  await page.getByRole('textbox', { name: 'Kata sandi' }).fill(password)
  await page.getByRole('button', { name: 'Masuk', exact: true }).click()
  await arriveInside(page, app)
}

export async function enter(page: Page, app: App) {
  await page.goto(address(app, '/login'))
  if (app === PUBLIC_SIGN_IN)
    await page.getByRole('button', { name: 'Masuk sebagai staf' }).click()
  await arriveInside(page, app)
}

export async function openPage(
  page: Page,
  app: App,
  path: string,
  seen: Watch,
) {
  await enter(page, app)
  await page.goto(address(app, path))
  await seen.settled()
}
