import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import { ROLES, sessionOf } from '../src/accounts'
import { enter } from '../src/session'
import { address, appAt } from '../src/site'
import type { App } from '../src/site'
import { watch } from '../src/watch'
import type { Watch } from '../src/watch'

const MENU = '[data-sidebar=content]'
const FAILURE =
  /gagal (di)?muat|terjadi kesalahan|tidak memiliki izin|sedang tidak tersedia/i

async function linksOf(page: Page, selector: string): Promise<string[]> {
  const links = await page
    .locator(selector)
    .evaluateAll((all) => all.map((link) => (link as HTMLAnchorElement).href))
  return [...new Set(links)].filter((link) => appAt(link))
}

async function openEveryGroup(page: Page) {
  const closed = page.locator(`${MENU} button[data-state=closed]`)
  while ((await closed.count()) > 0) await closed.first().click()
}

async function visit(page: Page, path: string, seen: Watch) {
  if ((await page.locator(MENU).count()) === 0) await page.goBack()
  await openEveryGroup(page)
  await page.locator(`${MENU} a[href="${path}"]`).first().click()
  const arrived = await page
    .waitForURL(({ pathname }) => pathname === path)
    .then(() => true)
    .catch(() => false)
  await seen.settled()
  const problems = await seen.problems()
  if (!arrived) problems.push(`stayed at ${new URL(page.url()).pathname}`)
  const failure = FAILURE.exec(await page.locator('body').innerText())
  if (failure) problems.push(`page says "${failure[0]}"`)
  return problems
}

async function appsInLauncher(page: Page): Promise<App[]> {
  const links = 'main a[href^="https://"]'
  await page.goto(address('account'))
  await page.locator(links).first().waitFor()
  return (await linksOf(page, links)).flatMap((link) => appAt(link) ?? [])
}

for (const { code } of ROLES) {
  test.describe(code, () => {
    test.use({ storageState: sessionOf(code) })

    test('every menu page opens and shows its data', async ({ page }) => {
      test.setTimeout(600_000)
      const seen = watch(page)
      const report: Record<string, string[]> = {}
      for (const app of await appsInLauncher(page)) {
        await enter(page, app)
        await seen.settled()
        const first = await seen.problems()
        if (first.length > 0) report[app] = first
        await openEveryGroup(page)
        const links = await linksOf(page, `${MENU} a`)
        if (links.length === 0) report[app] = [...first, 'the menu is empty']
        for (const link of links) {
          const path = new URL(link).pathname
          const problems = await visit(page, path, seen)
          if (problems.length > 0) report[`${app} ${path}`] = problems
        }
      }
      expect(report).toEqual({})
    })
  })
}
