import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import { sessionOf } from '../src/accounts'
import {
  chooseAction,
  chooseOption,
  deleteRow,
  findRow,
  STAMP,
} from '../src/records'
import { openPage } from '../src/session'
import type { App } from '../src/site'
import { watch } from '../src/watch'

interface RecordPage {
  role: string
  app: App
  path: string
  add: string
  name: string
  fields?: Record<string, string>
  choices?: string[]
  saveNew?: string
}

const PAGES: RecordPage[] = [
  {
    role: 'ACADEMIC_ADMIN',
    app: 'academic',
    path: '/learning/subject',
    add: 'Tambah',
    name: 'Nama Mata Pelajaran',
    fields: { 'Kode Mata Pelajaran': `E2E${STAMP}` },
  },
  {
    role: 'LIBRARIAN',
    app: 'library',
    path: '/categories',
    add: 'Tambah',
    name: 'Nama Kategori',
    fields: { 'Kode Kategori': `E2E${STAMP}` },
  },
  {
    role: 'COUNSELOR',
    app: 'counseling',
    path: '/ethics',
    add: 'Tambah',
    name: 'Judul Aturan',
    fields: {
      'Kode Aturan': `E2E${STAMP}`,
      Pasal: 'Pasal 1',
      'Poin Pelanggaran': '5',
      'Deskripsi Aturan': 'Dibuat oleh uji otomatis',
    },
  },
  {
    role: 'OPERATOR',
    app: 'correspondence',
    path: '/templates',
    add: 'Tambah',
    name: 'Nama Kategori',
    fields: { 'Kode Klasifikasi': `E2E${STAMP}` },
  },
  {
    role: 'EMPLOYEE_ADMIN',
    app: 'employee',
    path: '/job-positions',
    add: 'Tambah Jabatan',
    name: 'Nama Jabatan',
    choices: ['Kategori Jabatan'],
    saveNew: 'Tambah',
  },
  {
    role: 'INVENTORY_ADMIN',
    app: 'inventory',
    path: '/locations',
    add: 'Tambah Lokasi',
    name: 'Nama Lokasi',
    fields: { 'Kode Lokasi': `E2E${STAMP}` },
  },
  {
    role: 'TREASURER',
    app: 'finance',
    path: '/settings/funds',
    add: 'Tambah',
    name: 'Nama Pos',
    fields: { 'Kode Pos': `E2E${STAMP}` },
  },
  {
    role: 'PORTAL_ADMIN',
    app: 'portal',
    path: '/admin/tags',
    add: 'Tambah Tag',
    name: 'Nama Tag',
  },
  {
    role: 'ADMISSION_ADMIN',
    app: 'admission',
    path: '/admin/bank-accounts',
    add: 'Tambah Rekening',
    name: 'Atas Nama',
    fields: { 'Nama Bank': 'Bank Uji', 'Nomor Rekening': '1234567890' },
  },
  {
    role: 'ADMISSION_ADMIN',
    app: 'admission',
    path: '/admin/announcements',
    add: 'Buat Pengumuman',
    name: 'Judul',
    fields: { 'Isi Pengumuman': 'Dibuat oleh uji otomatis' },
  },
]

async function agreeWhenAsked(
  page: Page,
  answer: string,
  done: () => boolean | Promise<boolean>,
) {
  const question = page.getByRole('alertdialog')
  await expect
    .poll(async () => (await question.isVisible()) || (await done()))
    .toBe(true)
  if (await question.isVisible())
    await question.getByRole('button', { name: answer, exact: true }).click()
}

for (const record of PAGES) {
  test.describe(`${record.app} ${record.path}`, () => {
    test.use({ storageState: sessionOf(record.role) })

    test('a record is added, changed and deleted', async ({ page }) => {
      const seen = watch(page)
      const first = `Uji Otomatis ${STAMP}`
      const second = `Uji Berubah ${STAMP}`
      const form = page.getByRole('dialog')
      const name = form.getByRole('textbox', { name: record.name })

      await openPage(page, record.app, record.path, seen)
      await page.getByRole('button', { name: record.add, exact: true }).click()
      for (const [label, value] of Object.entries(record.fields ?? {}))
        await form.getByRole('textbox', { name: label }).fill(value)
      for (const label of record.choices ?? []) await chooseOption(page, label)
      await name.fill(first)
      await form
        .getByRole('button', { name: record.saveNew ?? 'Simpan', exact: true })
        .click()
      await expect(form).toBeHidden()
      await findRow(page, first, seen)

      await chooseAction(page, first, 'Ubah')
      await expect(name).toHaveValue(first)
      await name.fill(second)
      await form.getByRole('button', { name: 'Simpan', exact: true }).click()
      await agreeWhenAsked(page, 'Simpan', () => form.isHidden())
      await expect(form).toBeHidden()
      await findRow(page, second, seen)

      await deleteRow(page, second)
      expect(await seen.problems()).toEqual([])
    })
  })
}
