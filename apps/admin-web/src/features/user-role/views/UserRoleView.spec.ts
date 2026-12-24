// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { userRoleApi } from '../api/userRoleApi'
import ManageUserRoleDialog from '../components/ManageUserRoleDialog.vue'
import UserRoleView from './UserRoleView.vue'

addErrorSentences(identityErrors)

const held = vi.hoisted(() => ({
  perms: [] as string[],
  currentUserId: 'self-user',
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...codes: string[]) =>
      codes.some((code) => held.perms.includes(code)),
  }),
  useAuthSession: () => ({
    user: { value: { id: held.currentUserId } },
  }),
}))

vi.mock('../api/userRoleApi', () => ({
  userRoleApi: {
    listUsers: vi.fn(),
    getUserById: vi.fn(),
    updateUser: vi.fn(),
    listRoles: vi.fn(),
    assignRole: vi.fn(),
    unassignRole: vi.fn(),
  },
}))

const sampleUsers = [
  {
    id: 'self-user',
    username: 'admin.utama',
    name: 'Siti Aminah',
    roles: [{ id: 'role-1', code: 'STAFF_TU', name: 'Staf Tata Usaha' }],
    isActive: true,
    lastLoginAt: '2026-05-10T01:30:00Z',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-05-10T01:30:00Z',
  },
  {
    id: 'target-user',
    username: 'guru.budi',
    name: null,
    roles: [],
    isActive: false,
    lastLoginAt: null,
    createdAt: '2026-01-02T00:00:00Z',
    updatedAt: '2026-01-02T00:00:00Z',
  },
]

const sampleRoles = [
  {
    id: 'role-1',
    code: 'STAFF_TU',
    name: 'Staf Tata Usaha',
    description: null,
    isSystem: false,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    permissions: [],
  },
]

async function mountUserRoleView(initialUrl = '/setting/user') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/setting/user', name: 'UserRole', component: UserRoleView },
      {
        path: '/setting/user/:id/edit',
        name: 'UserRoleEdit',
        component: { template: '<div />' },
      },
    ],
  })
  await router.push(initialUrl)
  await router.isReady()

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(UserRoleView))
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

describe('UserRoleView and ManageUserRoleDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.perms = ['users.read', 'users.update', 'roles.read', 'roles.assign']
    held.currentUserId = 'self-user'
    vi.mocked(userRoleApi.listUsers).mockResolvedValue({
      data: sampleUsers,
      meta: { total: 2, page: 1, limit: 10 },
    })
    vi.mocked(userRoleApi.listRoles).mockResolvedValue(sampleRoles)
    vi.mocked(userRoleApi.assignRole).mockResolvedValue(undefined)
    vi.mocked(userRoleApi.unassignRole).mockResolvedValue(undefined)
  })

  it('shows name, username, roles and account status, and forwards URL filters to GET /users', async () => {
    const { wrapper } = await mountUserRoleView(
      '/setting/user?roleCode=STAFF_TU&search=budi&page=2&limit=20',
    )

    expect(userRoleApi.listUsers).toHaveBeenCalledWith({
      page: 2,
      limit: 20,
      roleCode: 'STAFF_TU',
      search: 'budi',
    })
    expect(wrapper.text()).toContain('admin.utama')
    expect(wrapper.text()).toContain('guru.budi')
    expect(wrapper.get('table').text()).toContain('Siti Aminah')
    expect(wrapper.get('table').text()).toContain('Staf Tata Usaha')
    expect(wrapper.text()).toContain('Aktif')
    expect(wrapper.text()).toContain('Nonaktif')
  })

  it('explicitly assigns and unassigns a selected role and surfaces 409/404 errors in ManageUserRoleDialog', async () => {
    vi.mocked(userRoleApi.assignRole).mockRejectedValueOnce(
      new ServiceRequestError(409, {
        code: 'ROLE_ALREADY_ASSIGNED',
        message: 'User already has this role',
      }),
    )

    const wrapper = mount(ManageUserRoleDialog, {
      props: {
        open: true,
        user: sampleUsers[1],
        roles: sampleRoles,
      },
      global: {
        stubs: {
          Dialog: { template: '<div><slot /></div>' },
          DialogContent: { template: '<div><slot /></div>' },
          DialogHeader: { template: '<div><slot /></div>' },
          DialogTitle: { template: '<h2><slot /></h2>' },
          DialogDescription: { template: '<p><slot /></p>' },
          DialogBody: { template: '<div><slot /></div>' },
          DialogFooter: { template: '<div><slot /></div>' },
        },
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

    const assignBtn = wrapper.get('[data-testid="assign-role-button"]')
    const unassignBtn = wrapper.get('[data-testid="unassign-role-button"]')
    expect(assignBtn.attributes('disabled')).toBeDefined()
    expect(unassignBtn.attributes('disabled')).toBeDefined()

    wrapper.vm.$emit('update:open', true)
    await wrapper
      .getComponent({ name: 'Select' })
      .vm.$emit('update:modelValue', 'role-1')
    await flushPromises()

    await assignBtn.trigger('click')
    await flushPromises()
    expect(userRoleApi.assignRole).toHaveBeenCalledWith('role-1', 'target-user')
    expect(wrapper.text()).toContain('Pengguna sudah memiliki role tersebut.')

    await unassignBtn.trigger('click')
    await flushPromises()
    expect(userRoleApi.unassignRole).toHaveBeenCalledWith(
      'role-1',
      'target-user',
    )
  })

  it('hides Kelola Role when roles.assign is absent and disables actions on self row', async () => {
    const { default: UserRoleActionCell } =
      await import('../components/UserRoleActionCell.vue')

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
          component: { template: '<div />' },
        },
      ],
    })
    await router.push('/setting/user')
    await router.isReady()

    held.perms = ['users.read', 'users.update', 'roles.read']
    const noAssign = mount(UserRoleActionCell, {
      props: { user: sampleUsers[1], roles: sampleRoles },
      global: {
        stubs: {
          Tooltip: { template: '<div><slot /></div>' },
          TooltipTrigger: { template: '<div><slot /></div>' },
          TooltipContent: { template: '<div><slot /></div>' },
          DropdownMenu: { template: '<div><slot /></div>' },
          DropdownMenuTrigger: { template: '<button><slot /></button>' },
          DropdownMenuContent: { template: '<div><slot /></div>' },
          DropdownMenuItem: {
            props: ['disabled'],
            template:
              '<button :disabled="disabled" @click="$emit(\'click\')"><slot /></button>',
          },
        },
        plugins: [router],
      },
    })
    expect(noAssign.find('[data-testid="edit-account-item"]').exists()).toBe(
      true,
    )
    expect(noAssign.find('[data-testid="manage-role-item"]').exists()).toBe(
      false,
    )

    held.perms = ['users.read', 'users.update', 'roles.read', 'roles.assign']
    const selfRow = mount(UserRoleActionCell, {
      props: { user: sampleUsers[0], roles: sampleRoles },
      global: {
        stubs: {
          Tooltip: { template: '<div><slot /></div>' },
          TooltipTrigger: { template: '<div><slot /></div>' },
          TooltipContent: { template: '<div><slot /></div>' },
          DropdownMenu: { template: '<div><slot /></div>' },
          DropdownMenuTrigger: { template: '<button><slot /></button>' },
          DropdownMenuContent: { template: '<div><slot /></div>' },
          DropdownMenuItem: {
            props: ['disabled'],
            template:
              '<button :disabled="disabled" @click="$emit(\'click\')"><slot /></button>',
          },
          ManageUserRoleDialog: { template: '<div />' },
        },
        plugins: [router],
      },
    })
    expect(
      selfRow.get('[data-testid="edit-account-item"]').attributes('disabled'),
    ).toBeDefined()
    expect(
      selfRow.get('[data-testid="manage-role-item"]').attributes('disabled'),
    ).toBeDefined()
  })
})
