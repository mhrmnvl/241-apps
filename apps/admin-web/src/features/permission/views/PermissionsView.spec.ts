// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { permissionsApi } from '../api/permissionsApi'
import PermissionsView from './PermissionsView.vue'

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
  },
}))

vi.mock('../api/permissionsApi', () => ({
  permissionsApi: {
    listPermissions: vi.fn(),
    syncPermissions: vi.fn(),
  },
}))

function mountView() {
  return mount(PermissionsView, {
    global: {
      plugins: [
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
}

describe('PermissionsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(permissionsApi.listPermissions).mockResolvedValue([
      {
        id: 'p-1',
        app: 'library',
        appLabel: 'Perpustakaan',
        module: 'library-catalog',
        moduleLabel: 'Katalog Perpustakaan',
        action: 'read',
        actionLabel: 'Lihat',
        code: 'library-catalog.read',
        description: 'Read library catalog',
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
      },
    ])
    vi.mocked(permissionsApi.syncPermissions).mockResolvedValue({
      message: 'Permission catalog synced successfully',
    })
  })

  it('renders permissions catalog with translated app label, module, code, and description', async () => {
    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Manajemen Permission')
    expect(wrapper.text()).toContain('Perpustakaan')
    expect(wrapper.text()).toContain('Katalog Perpustakaan')
    expect(wrapper.text()).toContain('library-catalog.read')
    expect(wrapper.text()).toContain('Read library catalog')
  })

  it('calls POST /permissions/sync on Sinkronisasi click, refetches list, and shows Indonesian toast', async () => {
    const wrapper = mountView()
    await flushPromises()

    await wrapper
      .get('[data-testid="sync-permissions-button"]')
      .trigger('click')
    await flushPromises()

    expect(permissionsApi.syncPermissions).toHaveBeenCalledTimes(1)
    expect(permissionsApi.listPermissions).toHaveBeenCalledTimes(2)
    expect(toast.success).toHaveBeenCalledWith(
      'Katalog permission tersinkron dengan definisi backend.',
    )
  })

  it('filters by code from the search field shown on phones', async () => {
    const wrapper = mountView()
    await flushPromises()

    const search = wrapper.get('.flex-col.md\\:hidden input')
    await search.setValue('CATALOG')
    expect(wrapper.text()).toContain('library-catalog.read')

    await search.setValue('students')
    expect(wrapper.text()).not.toContain('library-catalog.read')
    expect(wrapper.text()).toContain(
      'Tidak ada permission yang cocok dengan pencarian.',
    )
  })
})
