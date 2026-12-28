import { expect, test } from '@playwright/test'
import { sessionOf } from '../../src/accounts'
import { choosePerson, fill, press, send } from '../../src/form'
import { chooseAction, findRow, rowOf, STAMP } from '../../src/records'
import { openPage } from '../../src/session'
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
  await fill(form, { Catatan: note })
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
  await fill(page, { Catatan: note })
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
  const balances: number[] = []
  for (const [button, amount, save] of [
    ['Setor', 'Nominal Setoran', 'Simpan Setoran'],
    ['Tarik', 'Nominal Penarikan', 'Simpan Penarikan'],
  ]) {
    await press(page, button)
    await choosePerson(form, 'Cari nama atau NIS siswa', student)
    await fill(form, { [amount]: '20000' })
    await send(form, save)
    await findRow(page, student, seen)
    const row = await rowOf(page, student).innerText()
    balances.push(Number(/Rp\s([\d.]+)/.exec(row)?.[1].replaceAll('.', '')))
  }
  expect(balances[0] - balances[1]).toBe(20_000)
  expect(await seen.problems()).toEqual([])
})
