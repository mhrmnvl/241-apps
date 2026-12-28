import { expect, test } from '@playwright/test'
import { picture } from '../../src/files'
import { press, send, write } from '../../src/form'
import { deleteRow, rowOf, STAMP } from '../../src/records'
import { openAs, openPage } from '../../src/session'
import { address } from '../../src/site'
import { watch } from '../../src/watch'

test('a news item is written, read by visitors and removed', async ({
  browser,
  page: visitor,
}) => {
  const title = `Uji Berita ${STAMP}`
  const body = `Isi berita uji ${STAMP}.`
  const page = await openAs(
    browser,
    'PORTAL_ADMIN',
    'portal',
    '/admin/content/new/news',
  )
  const seen = watch(page)
  const gallery = page.getByRole('dialog')

  await write(page, 'Judul *', title)
  await write(page, 'Ringkasan', body)
  await page.getByRole('combobox').filter({ hasText: 'Pilih kategori' }).click()
  await page.getByRole('option', { name: 'Kegiatan' }).click()
  await page.locator('[contenteditable=true]').click()
  await page.keyboard.type(body)
  await press(page, 'Pilih gambar')
  await gallery
    .locator('input[type=file]')
    .setInputFiles(picture(`${title}.png`))
  await write(gallery, 'Teks alternatif *', title)
  await send(gallery, 'Gunakan gambar')
  await press(page, 'Terbitkan')
  await expect(
    page.getByRole('button', { name: 'Tarik ke draf' }),
  ).toBeVisible()

  await visitor.goto(address('portal', '/news'))
  await visitor.getByRole('link', { name: title }).first().click()
  await expect(visitor.getByRole('heading', { name: title })).toBeVisible()
  await expect(visitor.getByText(body).last()).toBeVisible()

  await openPage(page, 'portal', '/admin/news', seen)
  await expect(rowOf(page, title)).toContainText('Terbit')
  await deleteRow(page, title)
  await visitor.goto(address('portal', '/news'))
  await expect(
    visitor.getByRole('heading', { name: 'Berita', exact: true }),
  ).toBeVisible()
  await expect(visitor.getByText(title)).toBeHidden()
  expect(await seen.problems()).toEqual([])
})
