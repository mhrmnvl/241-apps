// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { describe, expect, it } from 'vitest'
import { createSeedPacks } from '../domain/seed-packs'
import { createMemoryPackStore } from '@/shared/storage/pack-store'
import CsvImportDialog from '../components/CsvImportDialog.vue'
import { setQuestionBankStoreForTesting } from '../composables/useQuestionBank'
import PackListView from '../views/PackListView.vue'

describe('PackListView & CsvImportDialog', () => {
  it('displays seeded packs, encodes special pack IDs in links, and shows empty state after deleting all packs', async () => {
    const base = createSeedPacks()[0]
    expect(base).toBeDefined()
    if (!base) return
    const specialPack = { ...base, id: 'ipa#1?x=2', title: 'IPA Khusus' }
    setQuestionBankStoreForTesting(createMemoryPackStore([specialPack]))
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/bank-soal',
          name: 'question-bank',
          component: PackListView,
        },
        {
          path: '/bank-soal/:packId',
          name: 'question-bank-editor',
          component: { template: '<div />' },
        },
        {
          path: '/main/kotak-bernomor',
          name: 'mystery-box-setup',
          component: { template: '<div />' },
        },
      ],
    })
    await router.push('/bank-soal')
    await router.isReady()

    const wrapper = mount(PackListView, {
      global: {
        plugins: [router],
        stubs: { Teleport: { template: '<div><slot /></div>' } },
      },
    })
    await flushPromises()
    expect(wrapper.text()).toContain('IPA Khusus')
    expect(wrapper.text()).toContain('12 soal')
    const editLink = wrapper.find('a[href*="/bank-soal/"]')
    expect(editLink.attributes('href')).toBe('/bank-soal/ipa%231%3Fx=2')

    await wrapper
      .get('[data-testid="pack-card"] button[aria-label="Hapus paket"]')
      .trigger('click')
    await flushPromises()
    await wrapper
      .get('[data-testid="confirm-delete-pack-btn"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="empty-packs-state"]').exists()).toBe(
      true,
    )
    wrapper.unmount()
  })

  it('previews CSV validation summary, resets file input value for re-selection, and handles read errors', async () => {
    const wrapper = mount(CsvImportDialog, {
      props: { open: true },
      global: { stubs: { Teleport: { template: '<div><slot /></div>' } } },
    })
    const csv =
      'tipe,pertanyaan,opsi_a,opsi_b,opsi_c,opsi_d,jawaban,poin\n' +
      'PG,Benar atau salah?,Benar,Salah,,,C,100\n' +
      'ISIAN,Pertanyaan valid,,,,,Jawaban,100\n'
    const file = new File([csv], 'soal.csv', { type: 'text/csv' })
    const input = wrapper.get('[data-testid="csv-file-input"]')
    let currentValue = 'C:\\fakepath\\soal.csv'
    Object.defineProperty(input.element, 'value', {
      configurable: true,
      get: () => currentValue,
      set: (v: string) => {
        currentValue = v
      },
    })
    Object.defineProperty(input.element, 'files', {
      configurable: true,
      value: [file],
    })
    await input.trigger('change')
    await flushPromises()
    expect(wrapper.text()).toContain('1 soal valid')
    expect(wrapper.text()).toContain('Baris 2')
    expect(currentValue).toBe('')

    const brokenFile = new File([''], 'rusak.csv', { type: 'text/csv' })
    brokenFile.text = () => Promise.reject(new Error('read failed'))
    Object.defineProperty(input.element, 'files', {
      configurable: true,
      value: [brokenFile],
    })
    await input.trigger('change')
    await flushPromises()
    expect(wrapper.text()).toMatch(/gagal dibaca/i)
    wrapper.unmount()
  })
})
