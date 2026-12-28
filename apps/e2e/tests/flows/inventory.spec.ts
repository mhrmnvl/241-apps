import { expect, test } from '@playwright/test'
import { daysFromNow, fill, pickDate, press, send } from '../../src/form'
import {
  chooseOption,
  deleteRow,
  findRow,
  rowOf,
  STAMP,
} from '../../src/records'
import { openAs, openPage } from '../../src/session'
import { watch } from '../../src/watch'

const PLACE = 'Uji Lokasi Tetap'
const ASSET = `Uji Aset ${STAMP}`
const PURPOSE = `Uji Pinjam ${STAMP}`
const APPROVER = 'VICE_PRINCIPAL_FACILITIES'

test('an asset is added, lent after an approval, returned and removed', async ({
  browser,
}) => {
  test.setTimeout(180_000)
  const page = await openAs(browser, 'INVENTORY_ADMIN', 'inventory', '/')
  const seen = watch(page)
  const form = page.getByRole('dialog')

  await openPage(page, 'inventory', '/workflows', seen)
  if (await page.getByText('Belum ada alur persetujuan').isVisible()) {
    await press(page, 'Susun Alur')
    await fill(form, { 'Kode role penyetuju tahap 1': APPROVER })
    await press(form, 'Hapus tahap 2')
    await send(form, 'Simpan Alur')
  }

  await openPage(page, 'inventory', '/locations', seen)
  if ((await rowOf(page, PLACE).count()) === 0) {
    await press(page, 'Tambah Lokasi')
    await fill(form, { 'Nama Lokasi': PLACE, 'Kode Lokasi': 'UJI' })
    await send(form, 'Simpan')
  }

  await openPage(page, 'inventory', '/assets/create', seen)
  await fill(page, { 'Nama Aset': ASSET, 'Harga Beli': '150000' })
  await chooseOption(page, 'Kategori')
  await chooseOption(page, 'Lokasi', PLACE)
  await chooseOption(page, 'Status', 'Tersedia')
  await chooseOption(page, 'Kondisi')
  await pickDate(page, 'Tanggal Pembelian')
  await press(page, 'Simpan')
  await findRow(page, ASSET, seen)
  await expect(rowOf(page, ASSET)).toContainText('1/1')

  await openPage(page, 'inventory', '/loans/create', seen)
  await fill(page, { 'Tujuan Peminjaman': PURPOSE })
  await pickDate(page, 'Rencana Tanggal Kembali', daysFromNow(2))
  await findRow(page, ASSET, seen)
  await rowOf(page, ASSET).getByRole('checkbox').click()
  await press(page, 'Ajukan Peminjaman')
  await findRow(page, PURPOSE, seen)
  await expect(rowOf(page, PURPOSE)).toContainText('Menunggu')

  const approver = await openAs(browser, APPROVER, 'inventory', '/approvals')
  await rowOf(approver, PURPOSE).getByRole('button').last().click()
  await send(approver.getByRole('dialog'), 'Setujui')

  await openPage(page, 'inventory', '/loans', seen)
  await findRow(page, PURPOSE, seen)
  await rowOf(page, PURPOSE).getByRole('button', { name: 'Kembalikan' }).click()
  await send(form, 'Konfirmasi Pengembalian')
  await expect(rowOf(page, PURPOSE)).toContainText('Dikembalikan')

  await openPage(page, 'inventory', '/assets', seen)
  await findRow(page, ASSET, seen)
  await deleteRow(page, ASSET)
  expect(await seen.problems()).toEqual([])
})
