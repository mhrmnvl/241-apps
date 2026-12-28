import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import {
  confirm,
  daysFromNow,
  fill,
  pickDate,
  press,
  send,
} from '../../src/form'
import { chooseAction, chooseOption, rowOf, STAMP } from '../../src/records'
import { CLASSROOM, PUPILS } from '../../src/school'
import { openAs, openPage } from '../../src/session'
import { watch } from '../../src/watch'

const [FIRST, SECOND] = PUPILS
const LEAVE = '/attendance/my-leave'
const SHORT_DATE = new Intl.DateTimeFormat('id-ID', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
  timeZone: 'Asia/Jakarta',
})

test('the homeroom teacher records a day, which reaches the recap', async ({
  browser,
}) => {
  const page = await openAs(
    browser,
    'HOMEROOM_TEACHER',
    'assessment',
    '/attendance/input',
  )
  const seen = watch(page)
  await chooseAction(page, /^VII\d/, 'Buka')
  await chooseAction(page, CLASSROOM, 'Buka')
  await press(page, 'Semua Hadir')
  await rowOf(page, FIRST.name).getByRole('combobox').click()
  await page.getByRole('option', { name: 'Sakit' }).click()
  await rowOf(page, FIRST.name).getByRole('textbox').fill(STAMP)
  await press(page, 'Simpan Kehadiran')
  await expect(page.getByText('Kehadiran berhasil disimpan')).toBeVisible()

  await page.reload()
  await expect(rowOf(page, FIRST.name).getByRole('combobox')).toHaveText(
    'Sakit',
  )
  await expect(rowOf(page, FIRST.name).getByRole('textbox')).toHaveValue(STAMP)

  await openPage(page, 'assessment', '/attendance/recap', seen)
  await chooseOption(page, 'Tingkat', 'VII')
  await chooseOption(page, 'Kelas', CLASSROOM)
  const sickDays = rowOf(page, FIRST.name).getByRole('cell').nth(2)
  await expect(sickDays).toHaveText(/^[1-9]/)
  await expect(rowOf(page, SECOND.name).getByRole('cell').nth(1)).toHaveText(
    /^[1-9]/,
  )
  expect(await seen.problems()).toEqual([])
})

async function freeTuesday(page: Page): Promise<Date> {
  const taken = await page.getByRole('main').innerText()
  let day = daysFromNow(14)
  while (day.getDay() !== 2) day = new Date(day.getTime() + 86_400_000)
  while (taken.includes(SHORT_DATE.format(day)))
    day = new Date(day.getTime() + 7 * 86_400_000)
  return day
}

async function askLeave(page: Page, day: Date, reason: string) {
  const form = page.getByRole('dialog').first()
  await press(page, 'Ajukan Izin')
  await chooseOption(page, 'Jenis', 'Izin')
  await pickDate(page, 'Mulai *', day)
  await pickDate(page, 'Sampai *', day)
  await fill(form, { 'Alasan *': reason })
  await send(form, 'Kirim')
}

test('a leave request is approved or refused', async ({ browser }) => {
  const page = await openAs(browser, 'TEACHER', 'employee', LEAVE)
  const seen = watch(page)
  const tuesday = await freeTuesday(page)
  const wednesday = new Date(tuesday.getTime() + 86_400_000)
  const [good, bad] = [`Setuju ${STAMP}`, `Tolak ${STAMP}`]
  await askLeave(page, tuesday, good)
  await askLeave(page, wednesday, bad)

  const approver = await openAs(
    browser,
    'PRESENCE_ADMIN',
    'employee',
    '/attendance/leave-approvals',
  )
  await rowOf(approver, good)
    .getByRole('button', { name: 'Setujui Pengajuan' })
    .click()
  await confirm(approver, 'Setujui')
  await expect(rowOf(approver, good)).toBeHidden()
  await rowOf(approver, bad)
    .getByRole('button', { name: 'Tolak Pengajuan' })
    .click()
  const refusal = approver.getByRole('dialog')
  await fill(refusal, { 'Alasan Penolakan *': bad })
  await send(refusal, 'Tolak Pengajuan')

  await openPage(page, 'employee', LEAVE, seen)
  await expect(rowOf(page, SHORT_DATE.format(tuesday))).toContainText(
    'Disetujui',
  )
  await expect(rowOf(page, bad)).toContainText('Ditolak')
  expect(await seen.problems()).toEqual([])
})
