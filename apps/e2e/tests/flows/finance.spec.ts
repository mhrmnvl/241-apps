import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import { sessionOf } from '../../src/accounts'
import { choosePerson, confirm, fill, press, send, write } from '../../src/form'
import {
  chooseAction,
  chooseOption,
  findRow,
  rowOf,
  STAMP,
} from '../../src/records'
import { openAs, openPage } from '../../src/session'
import { watch } from '../../src/watch'

test.use({ storageState: sessionOf('TREASURER') })

test('a bill is issued, paid at the counter and taken back', async ({
  page,
}) => {
  const seen = watch(page)
  const form = page.getByRole('dialog')
  const student = 'Siswa Contoh 801'
  const note = `Uji tagihan ${STAMP}`

  await openPage(page, 'finance', '/bills', seen)
  await press(page, 'Terbitkan Tagihan')
  await choosePerson(form, 'Cari nama atau kode', student)
  await choosePerson(form, 'Pilih jenis biaya', 'LDKS')
  await write(form, 'Catatan', note)
  await form.getByRole('button', { name: 'Terbitkan Tagihan' }).click()
  await expect(form).toBeHidden()
  const bill = page
    .getByRole('row')
    .filter({ hasText: student })
    .filter({ hasText: 'Belum Lunas' })
    .first()
  await expect(bill).toContainText('Rp 250.000')
  await bill.getByRole('button', { name: 'Detail' }).click()
  await expect(page.getByText(note)).toBeVisible()
  const detail = new URL(page.url()).pathname

  await openPage(page, 'finance', '/payments/new', seen)
  await choosePerson(page, 'Cari nama atau kode', student)
  await press(page, 'Bayar Semua')
  await write(page, 'Catatan', note)
  await press(page, 'Simpan')
  await seen.settled()

  await openPage(page, 'finance', detail, seen)
  await expect(page.getByText('Lunas', { exact: true }).first()).toBeVisible()
  expect(await seen.problems()).toEqual([])
})

test('savings are paid in and taken out', async ({ page }) => {
  const seen = watch(page)
  const form = page.getByRole('dialog')
  const student = 'Siswa Contoh 803'

  await openPage(page, 'finance', '/savings', seen)
  let before = 0
  let after = 0
  for (const [button, amount, save] of [
    ['Setor', 'Nominal Setoran', 'Simpan Setoran'],
    ['Tarik', 'Nominal Penarikan', 'Simpan Penarikan'],
  ] as const) {
    await press(page, button)
    await choosePerson(form, 'Cari nama atau NIS siswa', student)
    await fill(form, { [amount]: '20000' })
    await send(form, save)
    await findRow(page, student, seen)
    const row = await rowOf(page, student).innerText()
    before = after
    after = Number(/Rp\s([\d.]+)/.exec(row)?.[1]?.replaceAll('.', ''))
  }
  expect(before - after).toBe(20_000)
  expect(await seen.problems()).toEqual([])
})

async function addCash(page: Page, note: string, box?: string) {
  const seen = watch(page)
  await openPage(page, 'finance', '/transactions/new', seen)
  if (!box) await chooseOption(page, 'Arah Transaksi', 'Pemasukan')
  await choosePerson(page, 'Pilih pos dana', 'INFAQ')
  await expect(page.getByRole('option')).toHaveCount(0)
  await page.getByRole('combobox').filter({ hasText: 'Pilih kategori' }).click()
  await page.getByRole('option').first().click()
  await fill(page, { 'Nominal *': '15000', 'Uraian Transaksi *': note })
  if (box) await page.getByRole('checkbox', { name: box }).click()
  await press(page, 'Simpan')
  await page.waitForURL('**/transactions')
  await expect(rowOf(page, note)).toBeVisible()
}

test('an expense waits for the treasurer', async ({ browser, page }) => {
  const seen = watch(page)
  const [good, bad] = [`Uji disetujui ${STAMP}`, `Uji ditolak ${STAMP}`]
  await addCash(page, `Uji infaq ${STAMP}`)

  const staff = await openAs(browser, 'FINANCE_STAFF', 'finance', '/')
  for (const note of [good, bad])
    await addCash(staff, note, 'Simpan & Ajukan Persetujuan')
  await expect(rowOf(staff, good)).toContainText('Menunggu Persetujuan')

  await openPage(page, 'finance', '/approvals', seen)
  await chooseAction(page, good, 'Setujui')
  await confirm(page, 'Setujui')
  await expect(rowOf(page, good)).toBeHidden()
  await chooseAction(page, bad, 'Tolak')
  const refusal = page.getByRole('dialog')
  await refusal.getByRole('textbox').fill(bad)
  await send(refusal, 'Tolak Pengajuan')

  await openPage(staff, 'finance', '/transactions', watch(staff))
  await expect(rowOf(staff, good)).toContainText('Disetujui')
  await expect(rowOf(staff, bad)).toContainText('Ditolak')
  expect(await seen.problems()).toEqual([])
})
