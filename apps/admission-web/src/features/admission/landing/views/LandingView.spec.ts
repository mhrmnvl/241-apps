// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createTestPlugins } from '@/test/testUtils'
import * as landingPublicApi from '../api/landingPublicApi'
import { LANDING_DEFAULTS } from '@/test/landingDefaults'
import LandingView from './LandingView.vue'

async function openLanding() {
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
  return wrapper
}

describe('LandingView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(landingPublicApi, 'getPublishedLanding').mockResolvedValue({
      ...LANDING_DEFAULTS,
      hero: LANDING_DEFAULTS.hero,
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
    vi.spyOn(landingPublicApi, 'getCommunityStories').mockResolvedValue([])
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

  it('shows the texts of the server, and a way to try again without them', async () => {
    const landing = vi
      .spyOn(landingPublicApi, 'getPublishedLanding')
      .mockRejectedValueOnce(new Error('offline'))
      .mockResolvedValue(LANDING_DEFAULTS)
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

    const notice = wrapper.get('[data-test="landing-error"]')
    expect(notice.text()).toContain('Halaman ini belum dapat dimuat.')
    await notice.get('button').trigger('click')
    await flushPromises()

    expect(landing).toHaveBeenCalledTimes(2)
    expect(wrapper.find('[data-test="landing-error"]').exists()).toBe(false)
    const { hero, life, steps, faq, closing } = LANDING_DEFAULTS
    for (const text of [
      hero.description,
      life.photos[0].caption,
      ...steps.items.flatMap((step) => [step.title, step.description]),
      ...faq.items.flatMap((item) => [item.question, item.answer]),
      closing.description,
    ]) {
      expect(wrapper.text()).toContain(text)
    }
    wrapper.unmount()
  })

  it('tells the stories of the portal and none of its own', async () => {
    vi.spyOn(landingPublicApi, 'getCommunityStories').mockResolvedValue([
      {
        id: 's1',
        kind: 'PARENT',
        body: 'Anak kami betah.',
        name: 'Ibu Contoh',
        detail: 'Wali kelas 8',
        publishedAt: '2026-12-01T00:00:00Z',
      },
    ])
    const wrapper = await openLanding()
    const part = wrapper.get('#cerita').text()
    expect(part).toContain('Cerita orang tua')
    expect(part).toContain('Anak kami betah.')
    expect(part).toContain('Ibu Contoh')
    expect(part).toContain('Wali kelas 8')
    for (const { quote } of LANDING_DEFAULTS.stories.items) {
      expect(wrapper.text()).not.toContain(quote)
    }
    expect(wrapper.findAll('a[href="#cerita"]').length).toBeGreaterThan(0)
    wrapper.unmount()
  })

  it.each([
    ['has no stories', () => Promise.resolve([])],
    ['does not answer', () => Promise.reject(new Error('down'))],
  ])('leaves the stories out when the portal %s', async (_, answer) => {
    vi.spyOn(landingPublicApi, 'getCommunityStories').mockImplementation(answer)
    const wrapper = await openLanding()
    expect(wrapper.find('#cerita').exists()).toBe(false)
    expect(wrapper.find('a[href="#cerita"]').exists()).toBe(false)
    expect(wrapper.text()).toContain('Gelombang 1')
    expect(wrapper.find('#faq').exists()).toBe(true)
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
