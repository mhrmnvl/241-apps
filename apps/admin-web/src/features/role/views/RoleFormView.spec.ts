// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { rolesApi } from '../api/rolesApi'
import RoleFormView from './RoleFormView.vue'

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
  },
}))

vi.mock('../api/rolesApi', () => ({
  rolesApi: {
    listRoles: vi.fn(),
    getRoleById: vi.fn(),
    createRole: vi.fn(),
    updateRole: vi.fn(),
    deleteRole: vi.fn(),
    listPermissions: vi.fn(),
    getRoleUsage: vi.fn(),
  },
}))

const samplePerms = [
  {
    id: 'p-1',
    module: 'students',
    moduleLabel: 'Siswa',
    action: 'read',
    actionLabel: 'Lihat',
    code: 'students.read',
    description: 'Read students',
    app: 'academic',
    appLabel: 'Akademik',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  },
]

async function mountFormView(path: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/setting/role',
        name: 'Roles',
        component: { template: '<div />' },
      },
      {
        path: '/setting/role/create',
        name: 'RoleCreate',
        component: RoleFormView,
      },
      {
        path: '/setting/role/:id/edit',
        name: 'RoleEdit',
        component: RoleFormView,
        meta: {
          breadcrumbs: [
            { title: 'Pengaturan', href: '#' },
            { title: 'Manajemen Role', href: '/setting/role' },
            { title: 'Ubah Role' },
          ],
        },
      },
    ],
  })
  await router.push(path)
  await router.isReady()

  const wrapper = mount(RoleFormView, {
    global: {
      stubs: {
        AlertDialog: {
          props: ['open'],
          template: '<div v-if="open"><slot /></div>',
        },
        AlertDialogContent: { template: '<div><slot /></div>' },
        AlertDialogHeader: { template: '<div><slot /></div>' },
        AlertDialogTitle: { template: '<h3><slot /></h3>' },
        AlertDialogDescription: { template: '<p><slot /></p>' },
        AlertDialogFooter: { template: '<div><slot /></div>' },
      },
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

describe('RoleFormView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(rolesApi.listPermissions).mockResolvedValue(samplePerms)
    vi.mocked(rolesApi.getRoleUsage).mockResolvedValue([
      { roleCode: 'CUSTOM_INV', steps: 1, workflows: ['Peminjaman'] },
    ])
    vi.mocked(rolesApi.getRoleById).mockResolvedValue({
      id: 'r-1',
      code: 'CUSTOM_INV',
      name: 'Inventaris',
      description: 'Desc',
      isSystem: false,
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
      permissions: [samplePerms[0]],
    })
    vi.mocked(rolesApi.createRole).mockResolvedValue({
      id: 'r-new',
      code: 'NEW_ROLE',
      name: 'Role Baru',
      description: null,
      isSystem: false,
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
      permissions: [],
    })
  })

  it('displays inventory workflow usage alert when editing a referenced role', async () => {
    const { wrapper } = await mountFormView('/setting/role/r-1/edit')
    expect(wrapper.text()).toContain('Ubah Hak Akses Role')
    expect(wrapper.text()).toContain('Peminjaman')
  })

  it('creates a new role after confirmation dialog approval', async () => {
    const { wrapper, router } = await mountFormView('/setting/role/create')

    const inputs = wrapper.findAll('input')
    await inputs[0].setValue('Role Baru')
    await inputs[1].setValue('NEW_ROLE')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(wrapper.text()).toContain('Simpan Perubahan?')
    await wrapper.get('[data-testid="confirm-save-role"]').trigger('click')
    await flushPromises()

    expect(rolesApi.createRole).toHaveBeenCalledWith({
      name: 'Role Baru',
      code: 'NEW_ROLE',
      description: undefined,
      permissionIds: [],
    })
    expect(router.currentRoute.value.path).toBe('/setting/role')
  })

  it('clears the description of a role', async () => {
    const { wrapper } = await mountFormView('/setting/role/r-1/edit')

    await wrapper.get('[name="description"]').setValue(' ')
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    await wrapper.get('[data-testid="confirm-save-role"]').trigger('click')
    await flushPromises()

    expect(rolesApi.updateRole).toHaveBeenCalledWith('r-1', {
      name: 'Inventaris',
      description: null,
      permissionIds: ['p-1'],
    })
  })

  it('offers a retry instead of an empty form when the role fails to load', async () => {
    vi.mocked(rolesApi.getRoleById).mockRejectedValueOnce(new Error('offline'))
    const { wrapper } = await mountFormView('/setting/role/r-1/edit')

    expect(wrapper.find('form').exists()).toBe(false)
    expect(
      wrapper.get('button[form="role-form"]').attributes('disabled'),
    ).toBeDefined()

    await wrapper.get('[role="alert"] button').trigger('click')
    await flushPromises()
    expect(wrapper.find('form').exists()).toBe(true)
  })
})
