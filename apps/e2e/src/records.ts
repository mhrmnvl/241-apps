import { expect } from '@playwright/test'
import type { Page } from '@playwright/test'
import { SEARCH_DELAY_MS } from './watch'
import type { Watch } from './watch'

export const STAMP = Date.now().toString(36).toUpperCase()

export function rowOf(page: Page, name: string | RegExp) {
  return page.getByRole('row').filter({ hasText: name })
}

async function searchFor(page: Page, name: string, seen: Watch) {
  const search = page.locator('main').getByRole('searchbox')
  if ((await search.count()) > 0) await search.first().fill(name)
  await seen.settled(SEARCH_DELAY_MS)
}

export async function findRow(page: Page, name: string, seen: Watch) {
  await searchFor(page, name, seen)
  await expect(rowOf(page, name)).toBeVisible()
}

export async function isListed(page: Page, name: string, seen: Watch) {
  await searchFor(page, name, seen)
  return (await rowOf(page, name).count()) > 0
}

export async function chooseAction(
  page: Page,
  name: string | RegExp,
  action: string,
) {
  await rowOf(page, name).getByRole('button', { name: 'Opsi' }).click()
  await page.getByRole('menuitem', { name: action, exact: true }).click()
}

export async function deleteRow(page: Page, name: string) {
  const question = page.getByRole('alertdialog')
  await chooseAction(page, name, 'Hapus')
  const deleted = page.waitForResponse(
    (response) => response.request().method() === 'DELETE',
  )
  await question.getByRole('button', { name: /^(Ya, )?Hapus/ }).click()
  expect((await deleted).ok()).toBe(true)
  await expect(question).toBeHidden()
  await expect(rowOf(page, name)).toBeHidden()
}

export async function chooseOption(page: Page, label: string, option?: string) {
  await page.getByRole('combobox', { name: label }).click()
  const options = page.getByRole('option')
  await (option ? options.filter({ hasText: option }) : options).first().click()
}
