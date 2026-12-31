// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createTestPlugins } from '@/test/testUtils'
import * as landingPublicApi from '../api/landingPublicApi'
import { LANDING_DEFAULTS } from '@/test/landingDefaults'
import LandingPreviewView from './LandingPreviewView.vue'

describe('LandingPreviewView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(landingPublicApi, 'getActiveWaves').mockResolvedValue({
      waves: [],
      documentTypes: [],
    })
    vi.spyOn(landingPublicApi, 'getCommunityStories').mockResolvedValue([])
    vi.spyOn(landingPublicApi, 'getActiveDownloads').mockResolvedValue([])
  })

  it('renders draft preview banner and draft section overrides', async () => {
    vi.spyOn(landingPublicApi, 'getLandingDraftSections').mockResolvedValue({
      ...LANDING_DEFAULTS,
      hero: { ...LANDING_DEFAULTS.hero, eyebrow: 'Draf Khusus 2026' },
    })

    const { plugins, router } = createTestPlugins({
      routes: [
        {
          path: '/admin/landing/preview',
          name: 'admin-landing-preview',
          component: LandingPreviewView,
        },
        {
          path: '/admin/landing',
          name: 'admin-landing',
          component: { template: '<div />' },
        },
        { path: '/login', name: 'login', component: { template: '<div />' } },
        { path: '/', name: 'landing', component: { template: '<div />' } },
      ],
    })
    await router!.push('/admin/landing/preview')
    await router!.isReady()

    const wrapper = mount(LandingPreviewView, { global: { plugins } })
    await flushPromises()

    expect(wrapper.find('[data-test="draft-banner"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('Pratinjau draf')
    expect(wrapper.text()).toContain('Draf Khusus 2026')
    wrapper.unmount()
  })
})
