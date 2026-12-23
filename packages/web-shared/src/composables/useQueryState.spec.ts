// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import {
  queryBoolean,
  queryEnum,
  queryInt,
  queryPageSize,
  querySort,
  queryString,
  useQueryState,
} from './useQueryState'

async function mountWithRoute(initialUrl: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:pathMatch(.*)*', component: { template: '<div />' } }],
  })
  await router.push(initialUrl)
  await router.isReady()

  let state!: {
    page: ReturnType<typeof useQueryState<number>>
    search: ReturnType<typeof useQueryState<string>>
    status: ReturnType<typeof useQueryState<'ALL' | 'ACTIVE' | 'RETURNED'>>
    overdue: ReturnType<typeof useQueryState<boolean>>
    sort: ReturnType<typeof useQueryState<{ id: string; desc: boolean } | null>>
  }

  const Host = defineComponent({
    setup() {
      state = {
        page: useQueryState('page', queryInt(1)),
        search: useQueryState('search', queryString('')),
        status: useQueryState(
          'status',
          queryEnum(['ALL', 'ACTIVE', 'RETURNED'] as const, 'ACTIVE'),
        ),
        overdue: useQueryState('overdue', queryBoolean(false)),
        sort: useQueryState(
          'sort',
          querySort({ id: 'borrowedAt', desc: true }),
        ),
      }
      return () => null
    },
  })

  const wrapper = mount(Host, { global: { plugins: [router] } })
  return { wrapper, router, state }
}

describe('queryPageSize', () => {
  it('starts at 50 and never asks for more than 100 rows', () => {
    const codec = queryPageSize()
    expect(codec.defaultValue).toBe(50)
    expect(codec.parse(null)).toBe(50)
    expect(codec.parse('10')).toBe(10)
    expect(codec.parse('100')).toBe(100)
    expect(codec.parse('101')).toBe(50)
    expect(codec.parse('0')).toBe(50)
    expect(codec.serialize(50)).toBeUndefined()
    expect(codec.serialize(10)).toBe('10')
  })
})

describe('useQueryState', () => {
  it('hydrates valid query params and falls back safely on invalid values', async () => {
    const { wrapper, state } = await mountWithRoute(
      '/loans?page=3&search=fiqih&status=RETURNED&overdue=true&sort=dueDate:asc',
    )

    expect(state.page.value).toBe(3)
    expect(state.search.value).toBe('fiqih')
    expect(state.status.value).toBe('RETURNED')
    expect(state.overdue.value).toBe(true)
    expect(state.sort.value).toEqual({ id: 'dueDate', desc: false })
    wrapper.unmount()

    const invalid = await mountWithRoute(
      '/loans?page=abc&status=BOGUS&overdue=nope&sort=broken',
    )
    expect(invalid.state.page.value).toBe(1)
    expect(invalid.state.status.value).toBe('ACTIVE')
    expect(invalid.state.overdue.value).toBe(false)
    expect(invalid.state.sort.value).toEqual({ id: 'borrowedAt', desc: true })
    invalid.wrapper.unmount()
  })

  it('batches synchronous updates and omits default values from the URL', async () => {
    const { wrapper, router, state } = await mountWithRoute('/loans?page=4')

    state.status.value = 'RETURNED'
    state.overdue.value = true
    state.page.value = 1
    await flushPromises()

    expect(router.currentRoute.value.query).toEqual({
      status: 'RETURNED',
      overdue: 'true',
    })

    state.status.value = 'ACTIVE'
    state.overdue.value = false
    await flushPromises()

    expect(router.currentRoute.value.query).toEqual({})
    wrapper.unmount()
  })

  it('degrades to a local ref when no router is installed', () => {
    let tab!: ReturnType<typeof useQueryState<'loans' | 'fines'>>
    const Host = defineComponent({
      setup() {
        tab = useQueryState(
          'tab',
          queryEnum(['loans', 'fines'] as const, 'loans'),
        )
        return () => null
      },
    })
    const wrapper = mount(Host)
    expect(tab.value).toBe('loans')
    tab.value = 'fines'
    expect(tab.value).toBe('fines')
    wrapper.unmount()
  })
})
