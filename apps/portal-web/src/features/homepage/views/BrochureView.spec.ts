// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { PublicSchoolProfile } from '@/features/landing'
import { landingApi } from '@/features/landing/api/landingApi'
import BrochureView from './BrochureView.vue'

const profile: PublicSchoolProfile = {
  editorial: {
    hero: {
      headline: 'Contoh judul',
      description: 'Contoh uraian',
      primaryCtaLabel: 'Daftar',
      primaryCtaUrl: 'https://example.org',
      slides: [],
    },
    about: { missions: [], serviceHours: null, vision: 'Contoh visi' },
    highlights: [],
    gravityPills: [],
  },
  identity: null,
  academic: null,
  employee: null,
  student: null,
  syncedAt: '2026-12-28T00:00:00Z',
}

async function open() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(BrochureView, {
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return wrapper
}

afterEach(() => {
  vi.restoreAllMocks()
})

describe('BrochureView', () => {
  it('leaves out every part the school has not filled in yet', async () => {
    vi.spyOn(landingApi, 'getSchoolProfile').mockResolvedValue(profile)
    const wrapper = await open()
    expect(
      wrapper.findAll('.brochure h2').map((title) => title.text()),
    ).toEqual(['Visi', 'Daftar siswa baru'])
    expect(wrapper.find('dl').exists()).toBe(false)
  })

  it('prints on request', async () => {
    vi.spyOn(landingApi, 'getSchoolProfile').mockResolvedValue(profile)
    const print = vi.fn()
    vi.stubGlobal('print', print)
    const wrapper = await open()
    await wrapper.get('button').trigger('click')
    expect(print).toHaveBeenCalledOnce()
  })

  it('offers to load again when the profile fails', async () => {
    vi.spyOn(landingApi, 'getSchoolProfile')
      .mockRejectedValueOnce(new Error('down'))
      .mockResolvedValue(profile)
    const wrapper = await open()
    await wrapper.get('[role="alert"] button').trigger('click')
    await flushPromises()
    expect(wrapper.find('.brochure').exists()).toBe(true)
  })
})
