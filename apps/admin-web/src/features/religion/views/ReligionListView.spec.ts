// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { religionApi } from '../api/religionApi'
import ReligionListView from './ReligionListView.vue'

const held = vi.hoisted(() => ({ perms: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...codes: string[]) =>
      codes.some((code) => held.perms.includes(code)),
  }),
}))

vi.mock('../api/religionApi', () => ({
  religionApi: {
    list: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    remove: vi.fn(),
  },
}))

async function mountView(url = '/setting/religion?page=2&search=islam') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/setting/religion', component: ReligionListView }],
  })
  await router.push(url)
  await router.isReady()

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(ReligionListView))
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

describe('ReligionListView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.perms = [
      'religions.read',
      'religions.create',
      'religions.update',
      'religions.delete',
    ]
    vi.mocked(religionApi.list).mockResolvedValue({
      data: [{ id: 'rel-1', name: 'Islam', isActive: true }],
      meta: { total: 1, page: 2, limit: 50 },
    })
  })

  it('syncs paginated URL state to GET /religions and renders items', async () => {
    const { wrapper } = await mountView()

    expect(religionApi.list).toHaveBeenCalledWith({
      page: 2,
      limit: 50,
      search: 'islam',
      isActive: undefined,
    })
    expect(wrapper.text()).toContain('Agama')
    expect(wrapper.text()).toContain('Islam')
  })
})
