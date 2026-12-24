// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import type * as ClientsModule from '@/shared/api/clients'
import AuditLogsView from './AuditLogsView.vue'

const clientMocks = vi.hoisted(() => ({
  get: vi.fn(),
}))

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
  },
}))

vi.mock('@/shared/api/clients', async (importOriginal) => {
  const actual = await importOriginal<typeof ClientsModule>()
  return {
    ...actual,
    identityClient: {
      GET: clientMocks.get,
    },
  }
})

const LOG_WITH_USER = {
  id: 'log-1',
  userId: '550e8400-e29b-41d4-a716-446655440000',
  username: 'admin.utama',
  action: 'role.update',
  resource: 'roles',
  resourceId: 'role-99',
  metadata: { before: { name: 'Staf' }, after: { name: 'Staf TU' } },
  ipAddress: '10.0.0.5',
  userAgent: 'Mozilla/5.0 TestBrowser',
  createdAt: '2026-04-10T03:30:00Z',
}

const LOG_SYSTEM = {
  id: 'log-2',
  userId: null,
  username: null,
  action: 'permissions.sync',
  resource: 'permissions',
  resourceId: null,
  metadata: null,
  ipAddress: null,
  userAgent: null,
  createdAt: '2026-04-10T04:00:00Z',
}

function makePaginatedResponse(
  data: (typeof LOG_WITH_USER | typeof LOG_SYSTEM)[],
  page = 1,
  limit = 10,
  total = data.length,
) {
  return {
    data: {
      statusCode: 200,
      message: 'OK',
      data,
      meta: {
        page,
        limit,
        total,
        totalPages: Math.max(1, Math.ceil(total / limit)),
      },
    },
    response: new Response(null, { status: 200 }),
  }
}

const mountedWrappers: ReturnType<typeof mount>[] = []

async function mountView(initialUrl = '/setting/audit-log') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/setting/audit-log',
        name: 'AuditLogs',
        component: AuditLogsView,
      },
    ],
  })
  await router.push(initialUrl)
  await router.isReady()

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(AuditLogsView))
    },
  })

  const wrapper = mount(Host, {
    attachTo: document.body,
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
      stubs: {
        Teleport: {
          template: '<div><slot /></div>',
        },
      },
    },
  })
  mountedWrappers.push(wrapper)
  await flushPromises()
  return { wrapper, router }
}

describe('AuditLogsView', () => {
  afterEach(() => {
    vi.useRealTimers()
    while (mountedWrappers.length > 0) {
      mountedWrappers.pop()?.unmount()
    }
  })

  beforeEach(() => {
    vi.clearAllMocks()
    clientMocks.get.mockResolvedValue(
      makePaginatedResponse([LOG_WITH_USER, LOG_SYSTEM]),
    )
  })

  it('names the account, or Sistem when nobody was signed in', async () => {
    const { wrapper } = await mountView()

    expect(clientMocks.get).toHaveBeenCalledWith('/audit-logs', {
      params: { query: { page: 1, limit: 50 } },
    })
    const tableText = wrapper.get('table').text()
    expect(tableText).toContain('admin.utama')
    expect(tableText).not.toContain('550e8400')
    expect(tableText).toContain('Sistem')
    expect(tableText).toContain('role.update')
    expect(tableText).toContain('roles')
    expect(tableText).toContain('10.0.0.5')
  })

  it('reads page, limit, search, action, and resource from URL query and resets them on Reset click', async () => {
    const { wrapper, router } = await mountView(
      '/setting/audit-log?page=2&limit=25&search=tu&resource=roles&action=update',
    )

    expect(clientMocks.get).toHaveBeenCalledWith('/audit-logs', {
      params: {
        query: {
          page: 2,
          limit: 25,
          search: 'tu',
          resource: 'roles',
          action: 'update',
        },
      },
    })

    await wrapper.get('[data-testid="reset-audit-filters"]').trigger('click')
    await flushPromises()

    expect(router.currentRoute.value.query.search).toBeUndefined()
    expect(router.currentRoute.value.query.resource).toBeUndefined()
    expect(router.currentRoute.value.query.action).toBeUndefined()
    expect(clientMocks.get).toHaveBeenLastCalledWith('/audit-logs', {
      params: { query: { page: 1, limit: 50 } },
    })
  })

  it('syncs debounced resource and action filter inputs into URL query and resets page to 1', async () => {
    vi.useFakeTimers()
    const { wrapper, router } = await mountView('/setting/audit-log?page=3')

    await wrapper
      .get('[data-testid="audit-filter-resource"]')
      .setValue('students')
    await wrapper.get('[data-testid="audit-filter-action"]').setValue('delete')
    await vi.advanceTimersByTimeAsync(450)
    await flushPromises()

    expect(router.currentRoute.value.query.resource).toBe('students')
    expect(router.currentRoute.value.query.action).toBe('delete')
    expect(clientMocks.get).toHaveBeenLastCalledWith('/audit-logs', {
      params: {
        query: {
          page: 1,
          limit: 50,
          resource: 'students',
          action: 'delete',
        },
      },
    })
  })

  it('opens AuditLogDetailSheet with full userId and formatted metadata JSON and copies to clipboard', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined)
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText },
      configurable: true,
    })

    const { wrapper } = await mountView()
    const detailButtons = wrapper
      .get('table')
      .findAll('button')
      .filter((btn) => btn.text().trim() === 'Detail')

    await detailButtons[0]?.trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('Detail Log Aktivitas')
    expect(wrapper.text()).toContain(LOG_WITH_USER.userId)
    expect(wrapper.text()).toContain(LOG_WITH_USER.username)
    expect(wrapper.text()).toContain('role-99')
    expect(wrapper.text()).toContain('Mozilla/5.0 TestBrowser')
    expect(wrapper.text()).toContain('"Staf TU"')

    await wrapper.get('[data-testid="copy-audit-metadata"]').trigger('click')
    await flushPromises()

    expect(writeText).toHaveBeenCalledWith(
      JSON.stringify(LOG_WITH_USER.metadata, null, 2),
    )
    expect(toast.success).toHaveBeenCalledWith('Metadata disalin ke papan klip')
  })
})
