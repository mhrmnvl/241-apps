// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { makeTestUser } from '@/__tests__/fixtures'
import { homepageApi } from '../api/homepageApi'
import HomepageSectionSettingsView from './HomepageSectionSettingsView.vue'

describe('HomepageSectionSettingsView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    setActivePinia(createPinia())
    useAuthStore().setUser(
      makeTestUser(['portal-settings.read', 'portal-settings.update']),
    )
  })

  it('loads sections, validates itemCount 1..12, and saves via PATCH /portal/homepage/sections/{key}', async () => {
    vi.spyOn(homepageApi, 'getSections').mockResolvedValue([
      {
        id: 'sec-1',
        key: 'berita',
        itemCount: 4,
        isEnabled: true,
        displayOrder: 1,
      },
    ])
    const updateSpy = vi.spyOn(homepageApi, 'updateSection').mockResolvedValue({
      id: 'sec-1',
      key: 'berita',
      itemCount: 6,
      isEnabled: false,
      displayOrder: 1,
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const wrapper = mount(HomepageSectionSettingsView, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
      },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Berita Terbaru')

    const countInput = wrapper.get('input[type="number"]')
    await countInput.setValue('15')
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(updateSpy).not.toHaveBeenCalled()

    await countInput.setValue('6')
    await wrapper.get('button[role="switch"]').trigger('click')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(updateSpy).toHaveBeenCalledWith('berita', {
      itemCount: 6,
      isEnabled: false,
    })
  })

  it('says that the sections failed to load and retries', async () => {
    const getSections = vi
      .spyOn(homepageApi, 'getSections')
      .mockRejectedValue(new Error('offline'))
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(HomepageSectionSettingsView, {
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()
    expect(wrapper.text()).toContain('Bagian beranda belum bisa dimuat')

    const retry = wrapper
      .findAll('button')
      .find((button) => button.text() === 'Coba lagi')
    await retry?.trigger('click')
    expect(getSections).toHaveBeenCalledTimes(2)
  })
})
