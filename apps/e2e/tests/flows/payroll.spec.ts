import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import { confirm, fill, pickDate, press, send, write } from '../../src/form'
import { chooseOption, isListed, rowOf } from '../../src/records'
import { openAs, openPage } from '../../src/session'
import { watch } from '../../src/watch'

const COMPONENT = 'Uji Tunjangan'
const TEACHER = 'Uji Otomatis Guru'
const AMOUNT = 100_000 + (Math.floor(Date.now() / 1000) % 900_000)
const RUPIAH = formatRupiah(AMOUNT)
const NOW = new Date()
const LAST_MONTH = new Date(NOW.getFullYear(), NOW.getMonth() - 1, 1)
const [, MONTH_NAME = ''] = formatDate(LAST_MONTH, 'long').split(' ')
const NO_SALARY = 'Belum punya komponen gaji: '

test.setTimeout(400_000)

async function prepareComponent(page: Page) {
  const form = page.getByRole('dialog')
  if (await isListed(page, COMPONENT, watch(page))) return
  await press(page, 'Tambah Komponen')
  await write(form, 'Kode', 'UJI')
  await write(form, 'Nama', COMPONENT)
  await chooseOption(page, 'Jenis', 'Tunjangan Tetap')
  await send(form, 'Simpan')
}

async function setSalary(page: Page, employee: string, amount: number) {
  const seen = watch(page)
  const form = page.getByRole('dialog').first()
  await page.getByRole('main').getByRole('combobox').first().click()
  await page.keyboard.type(employee)
  await page.getByRole('option').filter({ hasText: employee }).first().click()
  await seen.settled()
  const old = rowOf(page, COMPONENT)
  if (await old.count()) {
    await old.getByRole('button', { name: 'Hapus Penetapan' }).click()
    await confirm(page, 'Hapus')
    await expect(old).toBeHidden()
  }
  await press(page, 'Tetapkan Gaji')
  await chooseOption(page, 'Komponen Gaji', COMPONENT)
  await fill(form, { 'Nominal (Rp)': String(amount) })
  await pickDate(page, 'Berlaku Mulai', LAST_MONTH)
  await send(form, 'Simpan')
  await expect(old).toBeVisible()
}

async function closeMonth(page: Page) {
  const month = rowOf(page, MONTH_NAME)
  await expect(month).toBeVisible()
  const close = month.getByRole('button', { name: 'Tutup Periode' })
  if (await close.count()) {
    await close.click()
    await confirm(page, 'Tutup Periode')
  }
  await expect(close).toBeHidden()
}

async function calculate(page: Page) {
  await openPage(page, 'employee', '/salary/runs', watch(page))
  const paid = await rowOf(page, MONTH_NAME).count()
  await press(page, 'Hitung Bulan')
  if (paid > 0) await chooseOption(page, 'Jenis Perhitungan', 'Penyesuaian')
  await press(page.getByRole('dialog'), 'Hitung')
  const refusal = page.getByText(NO_SALARY)
  await expect(
    page.getByRole('button', { name: 'Ajukan' }).or(refusal),
  ).toBeVisible()
  if (!(await refusal.isVisible())) return []
  const names = (await refusal.innerText()).replace(/\. .*$/s, '')
  return names.slice(NO_SALARY.length).split(', ')
}

test('a salary run reaches the payslip', async ({ browser }) => {
  const clerk = await openAs(
    browser,
    'PRESENCE_ADMIN',
    'employee',
    '/attendance/periods',
  )
  await closeMonth(clerk)

  const page = await openAs(
    browser,
    'PAYROLL_ADMIN',
    'employee',
    '/salary/components',
  )
  const seen = watch(page)
  await prepareComponent(page)
  await openPage(page, 'employee', '/salary/employee-salaries', seen)
  await setSalary(page, TEACHER, AMOUNT)
  const unpaid = await calculate(page)
  if (unpaid.length > 0) {
    await openPage(page, 'employee', '/salary/employee-salaries', seen)
    for (const name of unpaid) await setSalary(page, name, 100_000)
    expect(await calculate(page)).toEqual([])
  }
  await expect(
    page.getByRole('row', { name: `${TEACHER} e2e.teacher` }),
  ).toContainText(RUPIAH)
  await press(page, 'Ajukan')
  await expect(page.getByText('tidak dapat menyetujui')).toBeVisible()

  const path = new URL(page.url()).pathname
  const head = await openAs(browser, 'PRINCIPAL', 'employee', path)
  await press(head, 'Setujui')
  await confirm(head, 'Setujui')
  await expect(head.getByText('Final – disetujui')).toBeVisible()

  const teacher = await openAs(
    browser,
    'TEACHER',
    'employee',
    '/salary/my-payslip',
  )
  await expect(rowOf(teacher, COMPONENT)).toContainText(RUPIAH)
})
