// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { userRoleApi } from '../api/userRoleApi'
import UserEditView from './UserEditView.vue'

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
    info: vi.fn(),
  },
}))

vi.mock('../api/userRoleApi', () => ({
  userRoleApi: {
    getUserById: vi.fn(),
    updateUser: vi.fn(),
  },
}))

async function mountEditView() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/setting/user',
        name: 'UserRole',
        component: { template: '<div />' },
      },
      {
        path: '/setting/user/:id/edit',
        name: 'UserRoleEdit',
        component: UserEditView,
        meta: {
          breadcrumbs: [
            { title: 'Pengaturan', href: '#' },
            { title: 'Kelola Pengguna', href: '/setting/user' },
            { title: 'Ubah Akun' },
          ],
        },
      },
    ],
  })
  await router.push('/setting/user/u-1/edit')
  await router.isReady()

  const wrapper = mount(UserEditView, {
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
  return { wrapper, router }
}

describe('UserEditView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(userRoleApi.getUserById).mockResolvedValue({
      id: 'u-1',
      username: 'operator01',
      roles: [],
      isActive: true,
      lastLoginAt: null,
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    })
    vi.mocked(userRoleApi.updateUser).mockResolvedValue({
      id: 'u-1',
      username: 'operator02',
      isActive: true,
      lastLoginAt: null,
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    })
  })

  it('shows info toast and skips PATCH when no field changed', async () => {
    const { wrapper } = await mountEditView()

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(userRoleApi.updateUser).not.toHaveBeenCalled()
    expect(toast.info).toHaveBeenCalledWith(
      'Tidak ada perubahan untuk disimpan.',
    )
  })

  it('sends only changed username on PATCH and navigates back to UserRole', async () => {
    const { wrapper, router } = await mountEditView()

    const inputs = wrapper.findAll('input')
    await inputs[0].setValue('operator02')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(userRoleApi.updateUser).toHaveBeenCalledWith('u-1', {
      username: 'operator02',
    })
    expect(toast.success).toHaveBeenCalled()
    expect(router.currentRoute.value.name).toBe('UserRole')
  })

  it('blocks submit when password confirmation mismatches', async () => {
    const { wrapper } = await mountEditView()

    const inputs = wrapper.findAll('input')
    await inputs[1].setValue('rahasia panjang')
    await inputs[2].setValue('berbeda123')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(userRoleApi.updateUser).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Konfirmasi kata sandi tidak cocok.')
  })
})
