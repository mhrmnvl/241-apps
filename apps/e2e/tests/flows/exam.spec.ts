import {
  formatDate,
  toTimeInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { expect, test } from '@playwright/test'
import type { Browser, Page } from '@playwright/test'
import {
  EXAM_BROWSER_KEY,
  EXAM_BROWSER_NAME,
  useExamBrowser,
} from '../../src/exam-browser'
import { fill, pickDate, press, send, write } from '../../src/form'
import { chooseAction, chooseOption, rowOf, STAMP } from '../../src/records'
import { CLASSROOM, EXAM_SUBJECT, PUPILS } from '../../src/school'
import { openScores } from '../../src/scores'
import { openAs, openPage } from '../../src/session'
import { watch } from '../../src/watch'

const PACKAGE = `Uji Paket ${STAMP}`
const QUESTION = `Berapa hasil satu ditambah satu? ${STAMP}`
const ESSAY = `Jelaskan jawabanmu. ${STAMP}`
const [PUPIL] = PUPILS
const MINUTE = 60_000

test.setTimeout(8 * MINUTE)

async function allowExamBrowser(admin: Page) {
  await openPage(admin, 'exam', '/settings/seb', watch(admin))
  const form = admin.getByRole('dialog')
  const known = admin.getByRole('button', {
    name: `Hapus ${EXAM_BROWSER_NAME}`,
  })
  if (await known.count()) return
  await press(admin, 'Unggah .seb')
  await fill(form, {
    'Nama konfigurasi': EXAM_BROWSER_NAME,
    'Kunci konfigurasi': EXAM_BROWSER_KEY,
  })
  await form.locator('input[type=file]').setInputFiles({
    name: 'uji.seb',
    mimeType: 'application/octet-stream',
    buffer: Buffer.from(EXAM_BROWSER_NAME),
  })
  await send(form, 'Simpan')
}

async function writePackage(page: Page) {
  const form = page.getByRole('dialog')
  await press(page, 'Tambah')
  await write(form, 'Judul *', PACKAGE)
  await chooseOption(page, 'Mata Pelajaran *', EXAM_SUBJECT)
  await chooseOption(page, 'Tingkat *', 'VII')
  await press(form, 'Simpan')
  await press(page, 'Buat soal pertama')
  await write(page, 'Soal', QUESTION)
  for (const [index, letter] of ['A', 'B', 'C', 'D'].entries())
    await write(page, `Pilihan ${letter}`, String(index + 1))
  await page.getByRole('radio', { name: 'Kunci jawaban pilihan B' }).click()
  await press(page, 'Tambah soal')
  await chooseOption(page, 'Jenis', 'Uraian')
  await write(page, 'Soal', ESSAY)
  await press(page, 'Simpan 2 soal')
  await send(form, 'Simpan 2 soal')
  await expect(rowOf(page, QUESTION)).toBeVisible()
}

async function submitPackage(page: Page) {
  const seen = watch(page)
  await openPage(page, 'exam', '/exam/packages', seen)
  await chooseAction(page, EXAM_SUBJECT, 'Lihat Paket')
  await chooseAction(page, PACKAGE, 'Ajukan')
  await send(page.getByRole('alertdialog'), 'Ajukan')
}

async function approvePackage(admin: Page) {
  await openPage(admin, 'exam', '/exam/package-approvals', watch(admin))
  await chooseAction(admin, PACKAGE, 'Tinjau')
  await press(admin, 'Setujui')
}

async function planExam(page: Page): Promise<string> {
  const fields = page.getByRole('main').getByRole('combobox')
  const choose = async (index: number, name: string) => {
    await fields.nth(index).click()
    await page.getByRole('option').filter({ hasText: name }).first().click()
  }
  const now = Date.now()
  await openPage(page, 'exam', '/classwork/activities/new', watch(page))
  await choose(3, 'VII')
  await choose(5, EXAM_SUBJECT)
  await choose(6, PACKAGE)
  await choose(4, CLASSROOM)
  await page.keyboard.press('Escape')
  await choose(7, 'Token tetap')
  const [start, end] = [new Date(now + MINUTE), new Date(now + 120 * MINUTE)]
  await pickDate(page, 'Tanggal mulai', start)
  await pickDate(page, 'Tanggal selesai', end)
  await write(page, 'Jam mulai', toTimeInput(start))
  await write(page, 'Jam selesai', toTimeInput(end))
  await press(page, 'Simpan')
  await expect(page.getByText(EXAM_SUBJECT).first()).toBeVisible()
  await press(page, 'Bagikan jadwal')
  await send(page.getByRole('dialog'), 'Simpan')
  return toTimeInput(start).replace(':', '.')
}

async function openToday(page: Page) {
  await openPage(page, 'exam', '/classwork/schedules', watch(page))
  await chooseAction(page, formatDate(new Date(), 'long'), 'Lihat')
}

async function readToken(page: Page, start: string): Promise<string> {
  const card = page.getByRole('dialog')
  await expect(async () => {
    await openToday(page)
    const status = rowOf(page, start)
    await expect(status).toContainText('Berlangsung', { timeout: 3000 })
  }).toPass({ timeout: 2 * MINUTE, intervals: [10_000] })
  await chooseAction(page, start, 'Token')
  const line = card.getByText(/^Token ujian: [A-Z0-9]{6}$/)
  await expect(line).toBeVisible()
  return (await line.innerText()).slice(-6)
}

async function openExam(browser: Browser, start: string, token: string) {
  const page = await openAs(browser, PUPIL.session, 'exam', '/')
  await useExamBrowser(page)
  const exam = page.getByRole('listitem').filter({ hasText: `${start} –` })
  await expect(async () => {
    await openPage(page, 'exam', '/my-exams', watch(page))
    await exam.getByRole('button').click({ timeout: 3000 })
  }).toPass({ timeout: 2 * MINUTE, intervals: [10_000] })
  await write(page, 'Token ujian', token)
  await page.getByRole('button', { name: /^(Mulai|Lanjutkan) Ujian$/ }).click()
  return page
}

async function releaseDevice(admin: Page, start: string) {
  const form = admin.getByRole('dialog')
  await openToday(admin)
  await chooseAction(admin, start, 'Sesi')
  await chooseAction(admin, PUPIL.name, 'Lepas Sesi')
  await write(form, 'Alasan', STAMP)
  await send(form, 'Simpan')
}

async function answerAndSubmit(page: Page) {
  const choice = page.getByRole('button', { name: /^[A-D] 2$/ })
  const essay = page.getByRole('textbox', { name: 'Jawaban Anda' })
  const answer = async () => {
    await expect(choice.or(essay)).toBeVisible()
    await ((await essay.count()) ? essay.fill('Dua.') : choice.click())
  }
  await answer()
  await press(page, 'Selanjutnya')
  await answer()
  await press(page, 'Selesai & Kumpulkan')
  await press(page.getByRole('dialog'), 'Kumpulkan')
  await expect(
    page.getByRole('heading', { name: 'Ujian selesai' }),
  ).toBeVisible()
}

async function openGrading(page: Page, start: string) {
  await openPage(page, 'exam', '/classwork/grading', watch(page))
  await chooseAction(page, start, 'Buka')
}

async function gradeEssay(page: Page, start: string) {
  await openGrading(page, start)
  await expect(rowOf(page, PUPIL.name)).toContainText('Menunggu penilaian')
  await chooseAction(page, PUPIL.name, 'Nilai')
  const essay = rowOf(page, ESSAY).getByRole('textbox')
  await essay.fill('1')
  await essay.press('Enter')
  await expect(rowOf(page, ESSAY)).not.toContainText('Belum dinilai')
  await expect(async () => {
    await openGrading(page, start)
    const sent = rowOf(page, PUPIL.name)
    await expect(sent).toContainText('Terkirim', { timeout: 3000 })
  }).toPass({ timeout: 3 * MINUTE, intervals: [15_000] })
}

test('an exam is written, taken, graded and sent to the scores', async ({
  browser,
}) => {
  const admin = await openAs(browser, 'EXAM_ADMIN', 'exam', '/')
  const teacher = await openAs(browser, 'TEACHER', 'exam', '/exam/packages')
  await allowExamBrowser(admin)
  await writePackage(teacher)
  await submitPackage(teacher)
  await approvePackage(admin)
  const start = await planExam(teacher)
  const token = await readToken(teacher, start)

  await openExam(browser, start, token)
  const phone = await openExam(browser, start, token)
  await expect(phone.getByRole('alert')).toContainText('perangkat lain')
  await releaseDevice(admin, start)
  await phone.close()
  const again = await openExam(browser, start, token)
  await answerAndSubmit(again)
  await gradeEssay(teacher, start)

  await openScores(teacher, EXAM_SUBJECT, 'Sumatif')
  await expect(rowOf(teacher, PACKAGE)).toBeVisible()
})
