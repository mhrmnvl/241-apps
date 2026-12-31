// @vitest-environment happy-dom
import { QueryClient } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createTestPlugins } from '@/test/testUtils'
import { admissionKeys } from '../../shared/queryKeys'
import * as landingPublicApi from '../api/landingPublicApi'
import { LANDING_DEFAULTS } from '@/test/landingDefaults'
import { imageUrl, useLandingContent } from './useLandingContent'

describe('useLandingContent', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('resolves static src and uploaded imageId references', () => {
    expect(imageUrl({ src: '/hero/baiat.webp' })).toBe('/hero/baiat.webp')
    expect(imageUrl({ imageId: 'img-123' })).toContain(
      '/admissions/landing/images/img-123',
    )
  })

  it('hands the texts of the server on, and has none of its own when it fails', async () => {
    vi.spyOn(landingPublicApi, 'getPublishedLanding').mockResolvedValue({
      ...LANDING_DEFAULTS,
      hero: { ...LANDING_DEFAULTS.hero, eyebrow: 'PPDB 2026/2027' },
    })

    const { plugins } = createTestPlugins()
    const holder: { hook?: ReturnType<typeof useLandingContent> } = {}
    const wrapper = mount(
      defineComponent({
        setup() {
          holder.hook = useLandingContent('published')
          return {}
        },
        template: '<div />',
      }),
      { global: { plugins } },
    )

    await flushPromises()
    expect(holder.hook?.ready.value).toBe(true)
    expect(holder.hook?.content.value?.hero.eyebrow).toBe('PPDB 2026/2027')
    expect(holder.hook?.content.value?.closing.title).toBe(
      LANDING_DEFAULTS.closing.title,
    )

    vi.spyOn(landingPublicApi, 'getPublishedLanding').mockRejectedValue(
      new Error('offline'),
    )
    await holder.hook?.refetch()
    await flushPromises()
    expect(holder.hook?.error.value).toBe(true)
    wrapper.unmount()
  })

  it('sets error state in draft mode when draft fetch fails', async () => {
    vi.spyOn(landingPublicApi, 'getLandingDraftSections').mockRejectedValue(
      new Error('failed'),
    )

    const { plugins } = createTestPlugins()
    const holder: { hook?: ReturnType<typeof useLandingContent> } = {}
    const wrapper = mount(
      defineComponent({
        setup() {
          holder.hook = useLandingContent('draft')
          return {}
        },
        template: '<div />',
      }),
      { global: { plugins } },
    )

    await flushPromises()
    expect(holder.hook?.ready.value).toBe(true)
    expect(holder.hook?.error.value).toBe(true)
    wrapper.unmount()
  })

  it('uses an isolated draft preview key so admin draft overview cache is never overwritten', async () => {
    vi.spyOn(landingPublicApi, 'getLandingDraftSections').mockResolvedValue({
      ...LANDING_DEFAULTS,
      hero: { ...LANDING_DEFAULTS.hero, eyebrow: 'Pratinjau Draf' },
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const { plugins } = createTestPlugins({ queryClient })
    const adminOverview = {
      sections: LANDING_DEFAULTS,
      defaults: LANDING_DEFAULTS,
      hasUnpublishedChanges: true,
      publishedAt: null,
    }
    queryClient.setQueryData(admissionKeys.landingAdmin.draft(), adminOverview)

    const holder: { hook?: ReturnType<typeof useLandingContent> } = {}
    const wrapper = mount(
      defineComponent({
        setup() {
          holder.hook = useLandingContent('draft')
          return {}
        },
        template: '<div />',
      }),
      { global: { plugins } },
    )

    await flushPromises()
    expect(holder.hook?.content.value?.hero.eyebrow).toBe('Pratinjau Draf')
    expect(
      queryClient.getQueryData(admissionKeys.landingAdmin.draft()),
    ).toEqual(adminOverview)
    wrapper.unmount()
  })
})
