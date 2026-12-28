import type { Page } from '@playwright/test'
import { press } from './form'
import { CLASSROOM } from './school'
import { openPage } from './session'
import { watch } from './watch'

export async function openScores(page: Page, subject: string, part?: string) {
  const seen = watch(page)
  await openPage(page, 'assessment', '/', seen)
  await press(page, subject)
  await press(page, 'Tingkat 7')
  await page.getByRole('link', { name: `Kelas ${CLASSROOM}` }).click()
  await page.getByRole('tab', { name: 'Penilaian' }).click()
  if (part) await press(page, part)
  await seen.settled()
}
