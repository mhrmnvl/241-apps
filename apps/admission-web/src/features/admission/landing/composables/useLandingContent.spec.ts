// @vitest-environment happy-dom
import { QueryClient } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createTestPlugins } from '@/test/testUtils'
import { admissionKeys } from '../../shared/queryKeys'
import * as landingPublicApi from '../api/landingPublicApi'
import { LANDING_DEFAULTS } from '../data/landingDefaults'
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

  it('merges published sections with defaults and falls back on network failure', async () => {
    vi.spyOn(landingPublicApi, 'getPublishedLanding').mockResolvedValue({
      hero: { ...LANDING_DEFAULTS.hero, eyebrow: 'PPDB 2026/2027' },
      life: null,
      info: null,
      steps: null,
      faq: null,
      stories: null,
      closing: null,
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
    expect(holder.hook?.content.value.hero.eyebrow).toBe('PPDB 2026/2027')
    expect(holder.hook?.content.value.closing.title).toBe(
      LANDING_DEFAULTS.closing.title,
    )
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
      hero: { ...LANDING_DEFAULTS.hero, eyebrow: 'Pratinjau Draf' },
      life: null,
      info: null,
      steps: null,
      faq: null,
      stories: null,
      closing: null,
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const { plugins } = createTestPlugins({ queryClient })
    const adminOverview = {
      sections: { hero: LANDING_DEFAULTS.hero },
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
    expect(holder.hook?.content.value.hero.eyebrow).toBe('Pratinjau Draf')
    expect(
      queryClient.getQueryData(admissionKeys.landingAdmin.draft()),
    ).toEqual(adminOverview)
    wrapper.unmount()
  })
})
