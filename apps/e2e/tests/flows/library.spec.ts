import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import { sessionOf } from '../../src/accounts'
import { confirm, fill, press, write } from '../../src/form'
import {
  chooseAction,
  chooseOption,
  deleteRow,
  findRow,
  rowOf,
  STAMP,
} from '../../src/records'
import { openPage } from '../../src/session'
import { SEARCH_DELAY_MS, watch } from '../../src/watch'
import type { Watch } from '../../src/watch'

test.use({ storageState: sessionOf('LIBRARIAN') })

async function addBook(page: Page, title: string, copy: string, seen: Watch) {
  const form = page.getByRole('dialog')
  await openPage(page, 'library', '/catalog', seen)
  await press(page, 'Tambah')
  await chooseOption(page, 'Kategori Buku')
  await fill(form, { 'Judul Buku': title, Pengarang: 'Penulis Uji' })
  await press(form, 'Simpan')
  await expect(form).toBeHidden()

  await findRow(page, title, seen)
  await chooseAction(page, title, 'Eksemplar')
  await expect(page.getByRole('heading', { name: title })).toBeVisible()
  await press(page, 'Tambah')
  await fill(form, { 'Kode Eksemplar': copy })
  await press(form, 'Simpan')
  await expect(rowOf(page, copy)).toContainText('Tersedia')
}

async function lend(page: Page, student: string, copy: string, seen: Watch) {
  await openPage(page, 'library', '/circulation', seen)
  await fill(page, { 'Cari Nama / NIS Peminjam': student })
  await seen.settled(SEARCH_DELAY_MS)
  await chooseOption(page, 'Pilih Peminjam', student)
  await fill(page, { 'Kode / Barcode Eksemplar': copy })
  await press(page, 'Cek')
  await expect(page.getByText('Tersedia')).toBeVisible()
  await press(page, 'Catat Peminjaman')
  await expect(page.getByText('Tersedia')).toBeHidden()

  await openPage(page, 'library', '/loans', seen)
  await findRow(page, copy, seen)
  await expect(rowOf(page, copy)).toContainText('Aktif')
}

test('a book is added, lent, extended, returned and removed', async ({
  page,
}) => {
  const seen = watch(page)
  const title = `Uji Buku ${STAMP}`
  const copy = `UJI-${STAMP}`
  await addBook(page, title, copy, seen)
  const detail = new URL(page.url()).pathname

  await lend(page, 'Siswa Contoh 701', copy, seen)
  const row = await rowOf(page, copy).innerText()
  await chooseAction(page, copy, 'Perpanjang')
  await expect(rowOf(page, copy)).not.toHaveText(row)

  await openPage(page, 'library', '/circulation', seen)
  await page.getByRole('tab', { name: 'Pengembalian Cepat' }).click()
  await fill(page, { 'Kode / Barcode Eksemplar': copy })
  await press(page, 'Catat Pengembalian')
  await expect(page.getByText(`${title} (${copy})`)).toBeVisible()
  await expect(page.getByText('Tidak ada denda yang timbul.')).toBeVisible()

  await openPage(page, 'library', detail, seen)
  await expect(rowOf(page, copy)).toContainText('Tersedia')
  await deleteRow(page, copy)
  await openPage(page, 'library', '/catalog', seen)
  await findRow(page, title, seen)
  await deleteRow(page, title)
  expect(await seen.problems()).toEqual([])
})

test('a lost book gives a fine that is paid', async ({ page }) => {
  const seen = watch(page)
  const title = `Uji Hilang ${STAMP}`
  const copy = `UJI-H-${STAMP}`
  await addBook(page, title, copy, seen)
  await lend(page, 'Siswa Contoh 702', copy, seen)

  await chooseAction(page, copy, 'Tandai Hilang')
  const form = page.getByRole('dialog')
  await write(form, 'Biaya Ganti Rugi', '25000')
  await write(form, 'Keterangan', 'Uji otomatis')
  await press(form, 'Tandai Hilang')
  await expect(form).toBeHidden()

  await openPage(page, 'library', '/fines', seen)
  const fine = page.getByRole('row').filter({ hasText: 'Buku Hilang' }).first()
  await expect(fine).toContainText('Rp 25.000')
  await fine.getByRole('button', { name: 'Opsi' }).click()
  await page.getByRole('menuitem', { name: 'Tandai Lunas' }).click()
  await confirm(page, 'Tandai Lunas')
  await seen.settled()
  expect(await seen.problems()).toEqual([])
})
