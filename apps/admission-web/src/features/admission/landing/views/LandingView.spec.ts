// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createTestPlugins } from '@/test/testUtils'
import * as landingPublicApi from '../api/landingPublicApi'
import { LANDING_DEFAULTS } from '../data/landingDefaults'
import LandingView from './LandingView.vue'

describe('LandingView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(landingPublicApi, 'getPublishedLanding').mockResolvedValue({
      hero: LANDING_DEFAULTS.hero,
      life: null,
      info: null,
      steps: null,
      faq: null,
      stories: null,
      closing: null,
    })
    vi.spyOn(landingPublicApi, 'getActiveWaves').mockResolvedValue({
      waves: [
        {
          id: 'w-1',
          code: 'G1',
          name: 'Gelombang 1',
          startDate: '2026-01-01',
          endDate: '2026-12-31',
          quota: 100,
          registrationFee: 150000,
          remainingQuota: 60,
          academicYear: '2026/2027',
        },
      ],
      documentTypes: [
        {
          id: 'dt-1',
          code: 'AKTA',
          name: 'Akta Kelahiran',
          requirement: 'REQUIRED',
          isRequired: true,
          isActive: true,
          sortOrder: 0,
          lateDueMonths: null,
        },
      ],
    })
    vi.spyOn(landingPublicApi, 'getActiveDownloads').mockResolvedValue([
      {
        id: 'dl-1',
        title: 'Brosur PPDB 2026',
        description: 'Panduan pendaftaran',
        fileName: 'brosur.pdf',
        sizeBytes: 102400,
      },
    ])
  })

  it('renders landing sections, IDR wave fee, requirements, and download URL', async () => {
    const { plugins, router } = createTestPlugins({
      routes: [
        { path: '/', name: 'landing', component: LandingView },
        { path: '/login', name: 'login', component: { template: '<div />' } },
      ],
    })
    await router!.push('/')
    await router!.isReady()

    const wrapper = mount(LandingView, {
      global: { plugins },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Gelombang 1')
    expect(wrapper.text()).toMatch(/Rp\s?150\.000/)
    expect(wrapper.text()).toContain('Akta Kelahiran')
    expect(wrapper.text()).toContain('Brosur PPDB 2026')
    const downloadLink = wrapper.find(
      'a[href*="/admissions/downloads/dl-1/file"]',
    )
    expect(downloadLink.exists()).toBe(true)
    expect(wrapper.find('[data-test="draft-banner"]').exists()).toBe(false)
    wrapper.unmount()
  })

  it('redirects /?signup=1 to /login?signup=1', async () => {
    const { plugins, router } = createTestPlugins({
      routes: [
        { path: '/', name: 'landing', component: LandingView },
        { path: '/login', name: 'login', component: { template: '<div />' } },
      ],
    })
    await router!.push('/?signup=1')
    await router!.isReady()

    const wrapper = mount(LandingView, { global: { plugins } })
    await flushPromises()

    expect(router!.currentRoute.value.name).toBe('login')
    expect(router!.currentRoute.value.query.signup).toBe('1')
    wrapper.unmount()
  })

  it('tells the visitor when the files cannot be loaded, and tries again', async () => {
    const downloads = vi
      .spyOn(landingPublicApi, 'getActiveDownloads')
      .mockRejectedValueOnce(new Error('offline'))
    const { plugins, router } = createTestPlugins({
      routes: [
        { path: '/', name: 'landing', component: LandingView },
        { path: '/login', name: 'login', component: { template: '<div />' } },
      ],
    })
    await router!.push('/')
    await router!.isReady()
    const wrapper = mount(LandingView, { global: { plugins } })
    await flushPromises()

    const notice = wrapper.get('[data-test="downloads-error"]')
    expect(notice.text()).toContain('Berkas unduhan belum dapat dimuat.')

    downloads.mockResolvedValue([])
    await notice.get('button').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-test="downloads-error"]').exists()).toBe(false)
    wrapper.unmount()
  })
})
