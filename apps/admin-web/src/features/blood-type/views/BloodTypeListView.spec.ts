// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { bloodTypeApi } from '../api/bloodTypeApi'
import BloodTypeListView from './BloodTypeListView.vue'

const held = vi.hoisted(() => ({ perms: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...codes: string[]) =>
      codes.some((code) => held.perms.includes(code)),
  }),
}))

vi.mock('../api/bloodTypeApi', () => ({
  bloodTypeApi: {
    list: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    remove: vi.fn(),
  },
}))

async function mountView(url = '/setting/blood-type?search=O') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/setting/blood-type', component: BloodTypeListView }],
  })
  await router.push(url)
  await router.isReady()

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(BloodTypeListView))
    },
  })
  const wrapper = mount(Host, {
    global: {
      plugins: [
        router,
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
    },
  })
  await flushPromises()
  return { wrapper }
}

describe('BloodTypeListView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.perms = [
      'blood-types.read',
      'blood-types.create',
      'blood-types.update',
      'blood-types.delete',
    ]
    vi.mocked(bloodTypeApi.list).mockResolvedValue({
      data: [{ id: 'bt-1', name: 'O', isActive: true }],
      meta: { total: 1, page: 1, limit: 50 },
    })
  })

  it('syncs URL search filter to GET /blood-types and renders items', async () => {
    const { wrapper } = await mountView()

    expect(bloodTypeApi.list).toHaveBeenCalledWith({
      page: 1,
      limit: 50,
      search: 'O',
      isActive: undefined,
    })
    expect(wrapper.text()).toContain('Golongan Darah')
    expect(wrapper.text()).toContain('O')
  })
})
