// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { rolesApi } from '../api/rolesApi'
import RolesView from './RolesView.vue'

const held = vi.hoisted(() => ({ perms: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...codes: string[]) =>
      codes.some((code) => held.perms.includes(code)),
  }),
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

const sampleRoles = [
  {
    id: 'r-sys',
    code: 'SYS_ROLE',
    name: 'Role Sistem',
    description: 'Bawaan',
    isSystem: true,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    permissions: [],
  },
  {
    id: 'r-custom',
    code: 'CUSTOM_INV',
    name: 'Pengelola Inventaris',
    description: 'Kustom',
    isSystem: false,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    permissions: [],
  },
]

async function mountRolesView() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/setting/role', name: 'Roles', component: RolesView },
      {
        path: '/setting/role/create',
        name: 'RoleCreate',
        component: { template: '<div />' },
      },
      {
        path: '/setting/role/:id/edit',
        name: 'RoleEdit',
        component: { template: '<div />' },
      },
    ],
  })
  await router.push('/setting/role')
  await router.isReady()

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(RolesView))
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
  return { wrapper, router }
}

describe('RolesView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.perms = ['roles.read', 'roles.create', 'roles.update', 'roles.delete']
    vi.mocked(rolesApi.listRoles).mockResolvedValue(sampleRoles)
    vi.mocked(rolesApi.getRoleUsage).mockResolvedValue([
      { roleCode: 'CUSTOM_INV', steps: 2, workflows: ['Peminjaman Aset'] },
    ])
    vi.mocked(rolesApi.deleteRole).mockResolvedValue(undefined)
  })

  it('hides delete for system roles and includes inventory usage warning on custom role delete description', async () => {
    const { wrapper } = await mountRolesView()

    expect(wrapper.text()).toContain('Role Sistem')
    expect(wrapper.text()).toContain('Pengelola Inventaris')

    const actionCells = wrapper.get('table').findAllComponents(ActionCell)
    expect(actionCells).toHaveLength(2)
    expect(actionCells[0].props('hideDelete')).toBe(true)
    expect(actionCells[1].props('hideDelete')).toBe(false)
    expect(actionCells[1].props('deleteDescription')).toContain(
      'Peminjaman Aset',
    )
  })

  it('still loads roles normally when inventory getRoleUsage fails', async () => {
    vi.mocked(rolesApi.getRoleUsage).mockRejectedValueOnce(new Error('503'))
    const { wrapper } = await mountRolesView()

    expect(wrapper.text()).toContain('Role Sistem')
    expect(wrapper.text()).toContain('Pengelola Inventaris')
  })
})
