// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { DatePicker } from '@mts241alikhlash/ui'
import ReportCardFormatSettingsView from './ReportCardFormatSettingsView.vue'
import { reportFormatApi } from '../api/reportFormatApi'
import type { ReportCardFormatSettingsDto } from '../types'

const sampleSettings: ReportCardFormatSettingsDto = {
  printPlace: 'Bandung',
  printDate: '2026-12-19',
  conductScale: [
    { letter: 'A', label: 'Sangat baik' },
    { letter: 'B', label: 'Baik' },
    { letter: 'C', label: 'Cukup' },
    { letter: 'D', label: 'Perlu bimbingan' },
  ],
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(ReportCardFormatSettingsView, {
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
}

describe('ReportCardFormatSettingsView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('displays print place, formatted print date, and conduct scale without signers', async () => {
    vi.spyOn(reportFormatApi, 'getSettings').mockResolvedValue(
      structuredClone(sampleSettings),
    )

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Tempat Cetak')
    expect(wrapper.text()).toContain('Bandung')
    expect(wrapper.text()).toContain('19 Desember 2026')
    expect(wrapper.text()).toContain('Predikat Sikap dan Ekstrakurikuler')
    expect(wrapper.text()).toContain('Sangat baik')
    expect(wrapper.text()).not.toContain('Minimum')
    for (const gone of ['Mudir', 'NIAT', 'Wali Kelas']) {
      expect(wrapper.text()).not.toContain(gone)
    }
  })

  it('offers a retry when the settings cannot be loaded', async () => {
    vi.spyOn(reportFormatApi, 'getSettings')
      .mockRejectedValueOnce(new Error('offline'))
      .mockResolvedValue(structuredClone(sampleSettings))
    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Pengaturan rapor belum bisa dimuat')
    await wrapper
      .findAll('button')
      .find((btn) => btn.text() === 'Coba lagi')!
      .trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('Bandung')
  })

  it('edits print date with shared DatePicker and saves edited conduct scale', async () => {
    vi.spyOn(reportFormatApi, 'getSettings').mockResolvedValue(
      structuredClone(sampleSettings),
    )
    const saveSpy = vi
      .spyOn(reportFormatApi, 'saveSettings')
      .mockResolvedValue(structuredClone(sampleSettings))

    const wrapper = mountView()
    await flushPromises()

    const editButtons = wrapper
      .findAll('button')
      .filter((btn) => btn.text().trim() === 'Ubah')
    await editButtons[0]?.trigger('click')
    await flushPromises()

    expect(wrapper.findComponent(DatePicker).props('modelValue')).toBe(
      '2026-12-19',
    )
    expect(wrapper.find('input[type="date"]').exists()).toBe(false)

    await wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Batal')
      ?.trigger('click')
    await flushPromises()

    const scaleEditButtons = wrapper
      .findAll('button')
      .filter((btn) => btn.text().trim() === 'Ubah')
    await scaleEditButtons[1]?.trigger('click')
    await flushPromises()

    const wordInputs = wrapper.findAll('input')
    expect(wordInputs).toHaveLength(4)
    expect(wrapper.text()).not.toContain('Tambah Predikat')
    await wordInputs[3]?.setValue('Kurang')
    await wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan')
      ?.trigger('click')
    await flushPromises()

    expect(saveSpy).toHaveBeenCalledWith(
      expect.objectContaining({
        printPlace: 'Bandung',
        printDate: '2026-12-19',
        conductScale: [
          { letter: 'A', label: 'Sangat baik' },
          { letter: 'B', label: 'Baik' },
          { letter: 'C', label: 'Cukup' },
          { letter: 'D', label: 'Kurang' },
        ],
      }),
    )
  })

  it('sends null instead of empty string when printDate is cleared', async () => {
    vi.spyOn(reportFormatApi, 'getSettings').mockResolvedValue(
      structuredClone(sampleSettings),
    )
    const saveSpy = vi
      .spyOn(reportFormatApi, 'saveSettings')
      .mockResolvedValue({
        ...structuredClone(sampleSettings),
        printDate: null,
      })

    const wrapper = mountView()
    await flushPromises()

    const editButtons = wrapper
      .findAll('button')
      .filter((btn) => btn.text().trim() === 'Ubah')
    await editButtons[0]?.trigger('click')
    await flushPromises()

    wrapper.findComponent(DatePicker).vm.$emit('update:modelValue', '')
    await flushPromises()

    await wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan')
      ?.trigger('click')
    await flushPromises()

    expect(saveSpy).toHaveBeenCalledWith(
      expect.objectContaining({
        printDate: null,
      }),
    )
  })
})
