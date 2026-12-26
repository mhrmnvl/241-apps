// @vitest-environment happy-dom
import {
  QueryClient,
  VueQueryPlugin,
  type VueQueryPluginOptions,
} from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { defineComponent, h, type Plugin } from 'vue'
import { toast } from 'vue-sonner'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { userRoleApi } from '../api/userRoleApi'
import type { UserAccount } from '../types'
import ManageUserRoleDialog from '../components/ManageUserRoleDialog.vue'
import UserSessionsDialog from '../components/UserSessionsDialog.vue'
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
    unlockUser: vi.fn(),
    listSessions: vi.fn(),
    revokeSessions: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

const sampleUsers: [UserAccount, UserAccount] = [
  {
    id: 'self-user',
    username: 'admin.utama',
    name: 'Siti Aminah',
    roles: [{ id: 'role-1', code: 'STAFF_TU', name: 'Staf Tata Usaha' }],
    isActive: true,
    lockedUntil: null,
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
    lockedUntil: null,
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

const lockedUser = { ...sampleUsers[1], lockedUntil: '2026-05-10T02:00:00Z' }

const dialogStubs = {
  Dialog: { template: '<div><slot /></div>' },
  DialogContent: { template: '<div><slot /></div>' },
  DialogHeader: { template: '<div><slot /></div>' },
  DialogTitle: { template: '<h2><slot /></h2>' },
  DialogDescription: { template: '<p><slot /></p>' },
  DialogBody: { template: '<div><slot /></div>' },
  DialogFooter: { template: '<div><slot /></div>' },
}

function queryPlugin(): [Plugin, VueQueryPluginOptions] {
  return [
    VueQueryPlugin,
    {
      queryClient: new QueryClient({
        defaultOptions: { queries: { retry: false } },
      }),
    },
  ]
}

function mountRoleDialog(user: UserAccount) {
  return mount(ManageUserRoleDialog, {
    props: { open: true, user, roles: sampleRoles },
    global: { stubs: dialogStubs, plugins: [queryPlugin()] },
  })
}

function mountSessionsDialog() {
  return mount(UserSessionsDialog, {
    props: { open: true, user: sampleUsers[1] },
    global: { stubs: dialogStubs, plugins: [queryPlugin()] },
  })
}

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

const sampleSession = {
  id: 'session-1',
  userId: 'target-user',
  userAgent: 'Firefox di Linux',
  ipAddress: '10.0.0.7',
  expiresAt: '2026-05-11T01:30:00Z',
  lastUsedAt: '2026-05-10T01:30:00Z',
  revokedAt: null,
  createdAt: '2026-05-10T01:00:00Z',
  updatedAt: '2026-05-10T01:30:00Z',
}

interface RowAction {
  label: string
  disabled?: boolean
  onClick: () => unknown
}

function actionsIn(wrapper: VueWrapper, row = 0): RowAction[] {
  const cell = wrapper.get('table').findAllComponents(ActionCell)[row]
  return cell?.props('items') ?? []
}

function actionOf(wrapper: VueWrapper, label: string) {
  return actionsIn(wrapper).find((item) => item.label === label)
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

    const wrapper = mountRoleDialog(sampleUsers[1])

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
  })

  it('shows the roles the user has and only takes away one of those', async () => {
    const wrapper = mountRoleDialog(sampleUsers[0])
    const held = wrapper.get('[data-testid="held-roles"]')
    expect(held.text()).toContain('Staf Tata Usaha')

    await wrapper
      .getComponent({ name: 'Select' })
      .vm.$emit('update:modelValue', 'role-1')
    await flushPromises()
    const assignBtn = wrapper.get('[data-testid="assign-role-button"]')
    expect(assignBtn.attributes('disabled')).toBeDefined()

    await wrapper.get('[data-testid="unassign-role-button"]').trigger('click')
    await flushPromises()
    expect(userRoleApi.unassignRole).toHaveBeenCalledWith('role-1', 'self-user')

    await wrapper.setProps({ user: sampleUsers[1] })
    expect(held.text()).toContain('Belum memiliki role.')
    expect(
      wrapper
        .get('[data-testid="unassign-role-button"]')
        .attributes('disabled'),
    ).toBeDefined()
  })

  it('marks a locked account and unlocks it', async () => {
    vi.mocked(userRoleApi.listUsers).mockResolvedValue({
      data: [lockedUser],
      meta: { total: 1, page: 1, limit: 10 },
    })
    vi.mocked(userRoleApi.unlockUser).mockResolvedValue(undefined)
    const { wrapper } = await mountUserRoleView()
    expect(wrapper.get('table').text()).toContain('Terkunci')

    await actionOf(wrapper, 'Buka Kunci Akun')?.onClick()
    await flushPromises()
    expect(userRoleApi.unlockUser).toHaveBeenCalledWith('target-user')
    expect(toast.success).toHaveBeenCalledWith('Kunci akun berhasil dibuka.')
    expect(userRoleApi.listUsers).toHaveBeenCalledTimes(2)
  })

  it('lists the sessions of a user and signs out every device', async () => {
    held.perms = ['sessions.read', 'sessions.create']
    vi.mocked(userRoleApi.listSessions)
      .mockResolvedValueOnce([sampleSession])
      .mockResolvedValue([])
    vi.mocked(userRoleApi.revokeSessions).mockResolvedValue(undefined)
    const wrapper = mountSessionsDialog()
    await flushPromises()
    expect(userRoleApi.listSessions).toHaveBeenCalledWith('target-user')
    expect(wrapper.text()).toContain('Firefox di Linux')
    expect(wrapper.text()).toContain('10.0.0.7')

    await wrapper.get('[data-testid="revoke-sessions-button"]').trigger('click')
    await flushPromises()
    expect(userRoleApi.revokeSessions).toHaveBeenCalledWith('target-user')
    expect(wrapper.text()).toContain('Tidak ada sesi yang aktif.')
    expect(
      wrapper.find('[data-testid="revoke-sessions-button"]').exists(),
    ).toBe(false)
  })

  it('says that the sessions could not be loaded instead of showing none', async () => {
    held.perms = ['sessions.read', 'sessions.create']
    vi.mocked(userRoleApi.listSessions).mockRejectedValue(new Error('down'))
    const wrapper = mountSessionsDialog()
    await flushPromises()
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(wrapper.text()).not.toContain('Tidak ada sesi yang aktif.')
  })

  it('offers only permitted actions and disables them on the own row', async () => {
    const actionsOf = async (row: number) => {
      const { wrapper } = await mountUserRoleView()
      return actionsIn(wrapper, row).map((item) => [item.label, item.disabled])
    }

    held.perms = ['users.read', 'users.update', 'roles.read']
    expect(await actionsOf(1)).toEqual([['Ubah Akun', false]])

    held.perms = ['users.read', 'sessions.read']
    expect(await actionsOf(1)).toEqual([['Sesi Login', false]])

    held.perms = ['users.read', 'users.update', 'roles.read', 'roles.assign']
    expect(await actionsOf(1)).toEqual([
      ['Ubah Akun', false],
      ['Kelola Role', false],
    ])
    expect(await actionsOf(0)).toEqual([
      ['Ubah Akun', true],
      ['Kelola Role', true],
    ])
  })

  it('keeps search and the role filter reachable on phones', async () => {
    const { wrapper } = await mountUserRoleView()
    const toolbar = wrapper.get('.flex-col.md\\:hidden')
    expect(toolbar.find('input').exists()).toBe(true)
    expect(toolbar.get('[role="combobox"]').text()).toContain('Semua Role')
  })
})
