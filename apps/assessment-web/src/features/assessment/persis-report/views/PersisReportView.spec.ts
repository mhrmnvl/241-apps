// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { homeroomApi } from '@/features/assessment/homeroom'
import { ServiceRequestError } from '@/shared/api/clients'
import { persisReportApi } from '../api/persisReportApi'
import type { PersisClassStatusDto } from '../types'
import PersisReportView from './PersisReportView.vue'

const EMPTY: PersisClassStatusDto = {
  package: null,
  subjects: [],
  programs: [],
}
const FILLED: PersisClassStatusDto = {
  package: { packageCode: 'PKT-1', uploadedAt: '2026-12-17T08:00:00Z' },
  subjects: [
    {
      persisName: 'Tafsir',
      sourceSubject: "Tafsir Al-Qur'an",
      teacher: 'Asep',
      scored: 35,
      total: 35,
      state: 'ready',
    },
    {
      persisName: 'Ilmu Nahwu',
      sourceSubject: 'Nahwu',
      teacher: 'Ibnu',
      scored: 10,
      total: 35,
      state: 'incomplete',
    },
    {
      persisName: 'Hadis Adab',
      sourceSubject: null,
      teacher: null,
      scored: 0,
      total: 35,
      state: 'unmapped',
    },
  ],
  programs: [{ name: 'Daurah Santri', counts: { MT: 12, ST: 21, BS: 2 } }],
}

async function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(PersisReportView, {
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return wrapper
}

function button(wrapper: VueWrapper, text: string) {
  const found = wrapper.findAll('button').find((b) => b.text() === text)
  if (!found) throw new Error(`no button ${text}`)
  return found
}

describe('PersisReportView', () => {
  beforeEach(() => {
    vi.spyOn(homeroomApi, 'getClassrooms').mockResolvedValue([
      { id: 'class-1', code: 'VII-A', name: 'VII-A' },
    ])
  })
  afterEach(() => vi.restoreAllMocks())

  it('offers the filled files only after a package was uploaded', async () => {
    const getStatus = vi
      .spyOn(persisReportApi, 'getStatus')
      .mockResolvedValue(EMPTY)
    const uploadPackage = vi
      .spyOn(persisReportApi, 'uploadPackage')
      .mockResolvedValue(FILLED)
    const wrapper = await mountView()
    expect(getStatus).toHaveBeenCalledWith('class-1')
    expect(
      button(wrapper, 'Unduh Excel Terisi').attributes('disabled'),
    ).toBeDefined()

    const input = wrapper.get<HTMLInputElement>('input[type="file"]')
    const file = new File(['x'], 'paket.zip')
    Object.defineProperty(input.element, 'files', { value: [file] })
    await input.trigger('change')
    await flushPromises()

    expect(uploadPackage).toHaveBeenCalledWith('class-1', file)
    expect(wrapper.text()).toContain('Paket PKT-1 sudah diunggah.')
    for (const text of ['Siap', 'Belum lengkap', 'Tidak dipetakan', '10/35']) {
      expect(wrapper.text()).toContain(text)
    }
    expect(wrapper.text()).toContain('MT 12, ST 21, BS 2')
    expect(
      button(wrapper, 'Unduh Excel Terisi').attributes('disabled'),
    ).toBeUndefined()
  })

  it('downloads for the chosen class and shows why it was refused', async () => {
    vi.spyOn(persisReportApi, 'getStatus').mockResolvedValue(FILLED)
    const roster = vi
      .spyOn(persisReportApi, 'downloadRoster')
      .mockResolvedValue()
    vi.spyOn(persisReportApi, 'downloadFilled').mockRejectedValue(
      new ServiceRequestError(400, {
        code: 'PERSIS_PACKAGE_STUDENTS_DIFFER',
        message: 'Persis package students differ',
        data: { onlyInPackage: '0099', onlyInClass: '0078' },
      }),
    )
    const wrapper = await mountView()

    await button(wrapper, 'Unduh Daftar Siswa').trigger('click')
    await flushPromises()
    expect(roster.mock.calls[0]?.[0]).toBe('class-1')
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)

    await button(wrapper, 'Unduh Excel Terisi').trigger('click')
    await flushPromises()
    expect(wrapper.get('[role="alert"]').text()).toContain(
      'Hanya di paket: 0099. Hanya di aplikasi: 0078.',
    )
  })
})
