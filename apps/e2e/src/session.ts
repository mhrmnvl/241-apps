import type { Page } from '@playwright/test'
import { address } from './site'
import type { App } from './site'
import type { Watch } from './watch'

const STAFF_LOGIN: Partial<Record<App, string>> = { admission: '/login/staff' }

async function arriveInside(page: Page, app: App) {
  await page.waitForURL(
    ({ origin, pathname }) =>
      origin === address(app, '') && !/^\/(login|oauth)/.test(pathname),
  )
}

export async function fillSignIn(
  page: Page,
  app: App,
  login: string,
  password: string,
) {
  await page.waitForURL(address('account', '/login?**'))
  await page.getByRole('textbox', { name: 'Username atau email' }).fill(login)
  await page.getByRole('textbox', { name: 'Kata sandi' }).fill(password)
  await page.getByRole('button', { name: 'Masuk', exact: true }).click()
  await arriveInside(page, app)
}

export async function signIn(
  page: Page,
  app: App,
  login: string,
  password: string,
  path = '/login',
) {
  await page.goto(address(app, path))
  await fillSignIn(page, app, login, password)
}

export async function enter(page: Page, app: App) {
  await page.goto(address(app, STAFF_LOGIN[app] ?? '/login'))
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
