// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, RouterLinkStub } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { landingApi } from '@/features/landing/api/landingApi'
import { EXPLORE_CATEGORIES } from '../data/categories'
import { STAMPS } from '../data/stamps'
import ExploreCategoryView from './ExploreCategoryView.vue'
import ExploreView from './ExploreView.vue'

const makeGlobal = () => ({
  plugins: [
    [
      VueQueryPlugin,
      {
        queryClient: new QueryClient({
          defaultOptions: { queries: { retry: false } },
        }),
      },
    ] as [typeof VueQueryPlugin, object],
  ],
  stubs: { RouterLink: RouterLinkStub },
})

afterEach(() => {
  localStorage.clear()
  vi.restoreAllMocks()
})

describe('explore pages', () => {
  it('offers the passport and seven categories and nothing below', () => {
    localStorage.setItem('portal-explorer-stamps', 'math')
    const wrapper = mount(ExploreView, { global: makeGlobal() })
    const targets = wrapper
      .findAllComponents(RouterLinkStub)
      .filter((link) => link.classes('category-card'))
      .map((link) => link.props('to'))
    expect(targets).toEqual(
      EXPLORE_CATEGORIES.map(({ id }) => `/explore/${id}`),
    )
    expect(wrapper.findAll('.landing-home-canvas > *')).toHaveLength(3)
    expect(wrapper.findAll('.stamp--earned').map((s) => s.text())).toEqual([
      'Hitung',
    ])
  })

  it.each(EXPLORE_CATEGORIES.map(({ id, label }) => [id, label] as const))(
    'opens %s with its title, its tools and the way on',
    async (category, label) => {
      vi.spyOn(landingApi, 'getSchoolProfile').mockReturnValue(
        new Promise(() => undefined),
      )
      const wrapper = mount(ExploreCategoryView, {
        props: { category },
        global: makeGlobal(),
      })
      await vi.dynamicImportSettled()
      await flushPromises()
      expect(wrapper.get('h1').text()).toBe(label)
      const tools = STAMPS.filter(
        (stamp) => stamp.category === category && stamp.id !== 'lantern',
      )
      expect(
        tools.filter(({ id }) => !wrapper.find(`[id="${id}"]`).exists()),
      ).toEqual([])
      const links = wrapper.findAllComponents(RouterLinkStub)
      expect(
        links.filter((link) => link.text() === 'Semua kategori'),
      ).toHaveLength(2)
      const at = EXPLORE_CATEGORIES.findIndex(({ id }) => id === category)
      const next = EXPLORE_CATEGORIES[(at + 1) % EXPLORE_CATEGORIES.length]
      expect(links.at(-1)?.text()).toBe(`Berikutnya: ${next?.label}`)
      expect(links.at(-1)?.props('to')).toBe(`/explore/${next?.id}`)
      wrapper.unmount()
    },
  )

  it('says so when the facts of the school cannot be loaded', async () => {
    vi.spyOn(landingApi, 'getSchoolProfile').mockRejectedValue(
      new Error('down'),
    )
    const wrapper = mount(ExploreCategoryView, {
      props: { category: 'play' },
      global: makeGlobal(),
    })
    await vi.dynamicImportSettled()
    await vi.waitFor(() =>
      expect(wrapper.text()).toContain('Bagian ini belum bisa dimuat'),
    )
    expect(wrapper.find('#bermain').exists()).toBe(true)
    wrapper.unmount()
  })
})
