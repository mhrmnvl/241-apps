import { expect, test } from '@playwright/test'
import type { Browser, Page } from '@playwright/test'
import { accountPassword } from '../../src/accounts'
import { picture } from '../../src/files'
import {
  confirm,
  daysFromNow,
  fill,
  pickDate,
  press,
  send,
  write,
} from '../../src/form'
import {
  chooseAction,
  chooseOption,
  deleteRow,
  findRow,
  rowOf,
  STAMP,
} from '../../src/records'
import { openAs, openPage } from '../../src/session'
import { address } from '../../src/site'
import { watch } from '../../src/watch'

const APPLICANT = `Uji Pendaftar ${STAMP}`
const EMAIL = `uji-${STAMP.toLowerCase()}@example.com`
const NUMBER = String(Date.now()).padStart(15, '3')
const YEAR = 366
const FILES = ['Kartu Keluarga', 'Akta Kelahiran', 'Pas Foto']

test.setTimeout(6 * 60_000)

async function signUp(browser: Browser): Promise<Page> {
  const page = await (await browser.newContext()).newPage()
  const form = page.getByRole('dialog')
  await page.goto(address('admission', '/login?signup=1'))
  await fill(form, {
    'Nama Lengkap Calon Siswa': APPLICANT,
    Email: EMAIL,
    'Konfirmasi Kata Sandi': accountPassword(),
  })
  await form
    .getByRole('textbox', { name: 'Kata Sandi *', exact: true })
    .fill(accountPassword())
  await chooseOption(page, 'Tingkat Kelas yang Dituju', 'VII')
  await press(form, 'Daftar Sekarang')
  await page.waitForURL('**/registration/form')
  await page.getByRole('checkbox').click()
  await press(page, 'Mulai Isi Formulir')
  return page
}

async function goOn(page: Page, step: string) {
  await press(page, 'Selanjutnya')
  await expect(page.locator('main h2').first()).toHaveText(step)
}

async function writePersonalData(page: Page) {
  await fill(page, {
    'Tempat Lahir': 'Bandung',
    NIK: `${NUMBER}1`,
    'Anak ke-': '1',
    'Jumlah Saudara': '2',
  })
  await chooseOption(page, 'Jenis Kelamin')
  await chooseOption(page, 'Agama')
  await chooseOption(page, 'Yang Membiayai Sekolah')
  await pickDate(page, 'Tanggal Lahir', daysFromNow(-12 * YEAR))
}

async function writeParents(page: Page) {
  const parents = page.locator('main [data-slot="card"]')
  const father = parents.filter({ hasText: 'Ayah Kandung' }).last()
  const mother = parents.filter({ hasText: 'Ibu Kandung' }).last()
  for (const [index, parent] of [father, mother].entries()) {
    await fill(parent, {
      'Nama Lengkap': `Uji Orang Tua ${index}`,
      NIK: `${NUMBER}${index + 2}`,
    })
    await parent.getByRole('combobox', { name: 'Status Hidup' }).click()
    await page.getByRole('option', { name: 'Masih Hidup' }).click()
  }
  await fill(father, { 'Tempat Lahir': 'Bandung', 'No. HP': '081200000001' })
  await father.getByRole('combobox', { name: 'Pekerjaan' }).click()
  await page.getByRole('option').first().click()
  await pickDate(page, 'Tanggal Lahir', daysFromNow(-40 * YEAR))
}

async function writeAddress(page: Page) {
  await fill(page, {
    'Alamat (Jalan)': 'Jalan Uji 1',
    RT: '1',
    RW: '2',
    'Kode Pos': '40111',
  })
  for (const region of ['Provinsi', 'Kabupaten', 'Kecamatan', 'Desa'])
    await chooseOption(page, region)
  await chooseOption(page, 'Status Tempat Tinggal')
  await chooseOption(page, 'Jarak ke Sekolah')
  await chooseOption(page, 'Waktu Tempuh')
  await chooseOption(page, 'Transportasi')
}

async function uploadFiles(page: Page) {
  const form = page.getByRole('dialog')
  for (const file of FILES) {
    await rowOf(page, file).getByRole('button', { name: 'Opsi' }).click()
    await page.getByRole('menuitem', { name: 'Unggah' }).click()
    await form.locator('input[type=file]').setInputFiles(picture('uji.png'))
    await send(form, 'Unggah')
  }
}

async function pay(page: Page) {
  await page.getByRole('radio').first().check()
  await fill(page, {
    'Bank Pengirim': 'Bank Uji',
    'Nama Pemilik Rekening Pengirim': 'Uji Orang Tua',
  })
  await pickDate(page, 'Tanggal Transfer')
  await page.locator('input[type=file]').setInputFiles(picture('bukti.png'))
  await press(page, 'Unggah')
  await expect(page.getByText('Status Pembayaran')).toBeVisible()
}

async function openQueue(page: Page, queue: string) {
  const seen = watch(page)
  await openPage(page, 'admission', `/admin/${queue}`, seen)
  await findRow(page, APPLICANT, seen)
}

async function checkApplicant(admin: Page) {
  await openQueue(admin, 'payments')
  await press(rowOf(admin, APPLICANT), 'Verifikasi')
  await expect(rowOf(admin, APPLICANT)).toHaveCount(0)

  await openQueue(admin, 'document-reviews')
  await chooseAction(admin, APPLICANT, 'Periksa berkas')
  for (const file of FILES) {
    const slot = admin.getByRole('listitem').filter({ hasText: file })
    await slot.click()
    await press(admin, 'Setujui')
    await expect(slot).toContainText('Disetujui')
  }
  await press(admin, 'Kirim Hasil')
  await send(admin.getByRole('dialog'), 'Kirim hasil')
}

async function acceptApplicant(principal: Page) {
  await openQueue(principal, 'decisions')
  await chooseAction(principal, APPLICANT, 'Terima')
  await send(principal.getByRole('dialog'), 'Konfirmasi')
}

async function numberPupils(staff: Page) {
  const form = staff.getByRole('dialog')
  await openQueue(staff, 'enrollments')
  await press(staff, 'Penomoran NIS')
  await press(form, 'Susun NIS')
  await expect(form.last()).toContainText(APPLICANT)
  await press(form, 'Susun')
  await expect(form.getByRole('button', { name: 'Susun' })).toHaveCount(0)
}

async function enrolApplicant(staff: Page) {
  await openQueue(staff, 'enrollments')
  await staff.getByRole('checkbox', { name: `Pilih ${APPLICANT}` }).click()
  await write(staff, `NISN ${APPLICANT}`, NUMBER.slice(-10))
  await press(staff, 'Proses jadi siswa')
  await send(staff.getByRole('dialog'), 'Proses jadi siswa')
  await expect(staff.getByText('1 diproses, 0 bermasalah.')).toBeVisible()
}

test('an applicant signs up, pays and is accepted', async ({ browser }) => {
  const page = await signUp(browser)
  await writePersonalData(page)
  await goOn(page, 'Orang Tua/Wali')
  await writeParents(page)
  await goOn(page, 'Alamat')
  await writeAddress(page)
  await goOn(page, 'Sekolah Asal')
  await fill(page, {
    'Nama Sekolah Asal': 'SD Uji',
    'Tahun Lulus': String(daysFromNow(YEAR).getFullYear()),
  })
  await goOn(page, 'Prestasi & Beasiswa')
  await goOn(page, 'Berkas')
  await uploadFiles(page)
  await goOn(page, 'Pembayaran')
  await pay(page)
  await goOn(page, 'Review & Kirim')
  await press(page, 'Kirim Formulir')
  await confirm(page, 'Kirim')
  await expect(page.getByText('sedang diverifikasi')).toBeVisible()

  const admin = await openAs(browser, 'ADMISSION_ADMIN', 'admission', '/admin')
  await checkApplicant(admin)
  const principal = await openAs(browser, 'PRINCIPAL', 'admission', '/admin')
  await acceptApplicant(principal)
  await page.reload()
  await expect(page.locator('main')).toContainText('Diterima')
  const staff = await openAs(
    browser,
    'STUDENT_AFFAIRS_STAFF',
    'admission',
    '/admin',
  )
  await numberPupils(staff)
  await enrolApplicant(staff)

  const academic = await openAs(browser, 'ACADEMIC_ADMIN', 'academic', '/')
  const seen = watch(academic)
  await openPage(academic, 'academic', '/student', seen)
  await findRow(academic, APPLICANT, seen)
  await deleteRow(academic, APPLICANT)
})
