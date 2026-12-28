import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { expect } from '@playwright/test'
import type { Locator, Page } from '@playwright/test'

type Area = Page | Locator

export async function fill(area: Area, fields: Record<string, string>) {
  for (const [name, value] of Object.entries(fields))
    await area
      .getByRole('textbox', { name })
      .or(area.getByRole('spinbutton', { name }))
      .first()
      .fill(value)
}

export async function write(area: Area, name: string, value: string) {
  await fill(area, { [name]: value })
}

export async function press(area: Area, name: string) {
  await area.getByRole('button', { name, exact: true }).first().click()
}

export function daysFromNow(days: number): Date {
  return new Date(Date.now() + days * 86_400_000)
}

export async function pickDate(page: Page, label: string, day = new Date()) {
  await page.getByRole('button', { name: label }).first().click()
  const calendar = page.getByRole('dialog', { name: label })
  const wanted = calendar.getByRole('button', {
    name: formatDate(day, 'weekdayLong').replace(', 0', ', '),
  })
  await calendar.getByRole('button', { name: 'Next page' }).waitFor()
  if ((await wanted.count()) === 0) {
    const year = calendar.getByRole('button', {
      name: String(day.getFullYear()),
      exact: true,
    })
    await calendar.getByRole('button', { name: /^20\d\d$/ }).click()
    while ((await year.count()) === 0)
      await press(calendar, day < new Date() ? 'Sebelumnya' : 'Berikutnya')
    await year.click()
    const [, month = ''] = formatDate(day).split(' ')
    await press(calendar, month)
  }
  await wanted.click()
}

export async function choosePerson(area: Area, field: string, name: string) {
  const page = 'page' in area ? area.page() : area
  await area.getByRole('combobox').filter({ hasText: field }).first().click()
  await page.keyboard.type(name)
  await page.getByRole('option').filter({ hasText: name }).first().click()
}

export async function send(area: Locator, name: string) {
  await press(area, name)
  await expect(area).toHaveCount(0)
}

export async function confirm(page: Page, name: string) {
  await send(page.getByRole('alertdialog'), name)
}
