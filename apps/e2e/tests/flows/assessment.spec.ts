import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import { confirm, fill, press, send, write } from '../../src/form'
import {
  chooseAction,
  chooseOption,
  deleteRow,
  rowOf,
  STAMP,
} from '../../src/records'
import { CLASSROOM, PUPILS, SUBJECT } from '../../src/school'
import { openAs, openPage } from '../../src/session'
import { watch } from '../../src/watch'

const TASK = `Uji Harian ${STAMP}`
const NOTE = `Pertahankan ${STAMP}`
const [FIRST, SECOND] = PUPILS

test.describe.configure({ mode: 'serial' })

async function openClass(page: Page, part?: string) {
  const seen = watch(page)
  await openPage(page, 'assessment', '/', seen)
  await press(page, SUBJECT)
  await press(page, 'Tingkat 7')
  await page.getByRole('link', { name: `Kelas ${CLASSROOM}` }).click()
  await page.getByRole('tab', { name: 'Penilaian' }).click()
  if (part) await press(page, part)
  await seen.settled()
}

async function enterScores(page: Page, scores: string[]) {
  const fields = page.getByRole('main').getByRole('spinbutton')
  for (const [index, score] of scores.entries())
    await fields.nth(index).fill(score)
  await press(page, 'Simpan')
  await send(page.getByRole('dialog'), 'Simpan')
}

async function openReportCards(page: Page) {
  await openPage(page, 'assessment', '/report-card', watch(page))
  await chooseOption(page, 'Tingkat', 'VII')
  await chooseOption(page, 'Kelas', CLASSROOM)
  await expect(rowOf(page, FIRST.name)).toBeVisible()
}

async function takeBackReportCard(page: Page) {
  if ((await rowOf(page, FIRST.name).getByText('Diterbitkan').count()) === 0)
    return
  await chooseAction(page, FIRST.name, 'Batalkan Terbit')
  await expect(rowOf(page, FIRST.name)).toContainText('Draf')
}

test('a teacher weighs, enters and sends scores', async ({ browser }) => {
  const operator = await openAs(browser, 'OPERATOR', 'assessment', '/')
  await openReportCards(operator)
  await takeBackReportCard(operator)

  const page = await openAs(browser, 'TEACHER', 'assessment', '/')
  const seen = watch(page)
  const form = page.getByRole('dialog')
  await openClass(page)
  await page.getByRole('tab', { name: 'Bobot' }).click()
  await press(page, 'Atur Bobot')
  await press(form, 'Isi Standar')
  await send(form, 'Simpan')

  await openClass(page, 'Sumatif')
  const old = page.getByRole('row').filter({ hasText: 'Uji Harian' })
  while ((await old.count()) > 0) {
    const name = await old.first().getByRole('cell').nth(1).innerText()
    await deleteRow(page, name)
  }
  await press(page, 'Tambah')
  await fill(form, { 'Nama Tugas': TASK })
  await send(form, 'Simpan')
  await chooseAction(page, TASK, 'Nilai')
  await enterScores(page, ['85', '90'])

  await openClass(page, 'ASAS')
  const create = page.getByRole('button', { name: 'Buat Penilaian ASAS' })
  if (await create.isVisible()) {
    await create.click()
    await send(form, 'Simpan')
  }
  await enterScores(page, ['80', '95'])

  await openClass(page)
  await expect(rowOf(page, FIRST.name)).toContainText(/85\s*80\s*83\s*B/)
  await expect(rowOf(page, SECOND.name)).toContainText(/90\s*95\s*92\s*A/)
  await page.getByRole('button', { name: /^Kirim/ }).click()
  await confirm(page, 'Ya, Kirim')
  await expect(page.getByText('Nilai berhasil dikirim')).toBeVisible()
  expect(await seen.problems()).toEqual([])
})

test('the homeroom teacher completes the report data', async ({ browser }) => {
  const page = await openAs(
    browser,
    'HOMEROOM_TEACHER',
    'assessment',
    '/class-teacher/score-status',
  )
  const seen = watch(page)
  await expect(rowOf(page, SUBJECT)).toContainText('Terkirim')

  await openPage(page, 'assessment', '/class-teacher/report-data', seen)
  await chooseAction(page, FIRST.name, 'Ubah')
  for (const trait of ['Ibadah', 'Akhlak', 'Kerajinan'])
    await chooseOption(page, trait, 'Sangat baik')
  const sickDays = page.getByRole('spinbutton', { name: 'Sakit' })
  for (const _again of [1, 2]) {
    await sickDays.click()
    await page.keyboard.type('1')
  }
  await expect(sickDays).toHaveValue(/^1\b/)
  await write(page, 'Catatan wali kelas', NOTE)
  await press(page, 'Simpan')
  await expect(page.getByText('Data rapor disimpan.')).toBeVisible()

  await openPage(page, 'assessment', '/class-teacher/ledger', seen)
  await expect(rowOf(page, FIRST.name)).toContainText('83')
  expect(await seen.problems()).toEqual([])
})

test('a published report card reaches the student', async ({ browser }) => {
  const page = await openAs(browser, 'OPERATOR', 'assessment', '/')
  const seen = watch(page)
  await openReportCards(page)
  await expect(rowOf(page, FIRST.name)).toContainText('83.00')
  await chooseAction(page, FIRST.name, 'Terbitkan')
  await expect(rowOf(page, FIRST.name)).toContainText('Diterbitkan')

  const path = '/my/report-card'
  const pupil = await openAs(browser, FIRST.session, 'assessment', path)
  const card = rowOf(pupil, CLASSROOM)
  await expect(card).toContainText('83.00')
  await card.getByRole('button', { name: 'Lihat Rapor' }).click()
  await expect(pupil.getByText(NOTE)).toBeVisible()

  await takeBackReportCard(page)
  await openPage(pupil, 'assessment', path, watch(pupil))
  await expect(rowOf(pupil, CLASSROOM)).toBeHidden()
  expect(await seen.problems()).toEqual([])
})
