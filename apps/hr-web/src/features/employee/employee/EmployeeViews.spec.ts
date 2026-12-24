// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import EmployeeListView from './views/EmployeeListView.vue'
import EmployeeAccountView from './views/EmployeeAccountView.vue'
import type { Employee } from './types'

const heldPermissions = new Set<string>()
const listMock = vi.fn()
const listAllMock = vi.fn()
const toggleActiveMock = vi.fn()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => heldPermissions.has(perm),
  }),
}))

vi.mock('./api/employeeApi', () => ({
  employeeApi: {
    list: (...args: unknown[]) => listMock(...args),
    listAll: (...args: unknown[]) => listAllMock(...args),
    toggleActive: (...args: unknown[]) => toggleActiveMock(...args),
    remove: vi.fn(),
    update: vi.fn(),
    create: vi.fn(),
    createPosition: vi.fn(),
    deletePosition: vi.fn(),
    exportExcel: vi.fn(),
    downloadTemplate: vi.fn(),
    bulkImport: vi.fn(),
    resolveBulkImport: vi.fn(),
  },
}))

vi.mock('../position-category/composables/usePositionCategories', () => ({
  useAllPositionCategories: () => ({
    data: { value: [{ id: 'cat-1', code: 'ACADEMIC', name: 'Akademik' }] },
  }),
}))

vi.mock('../position/composables/usePositions', () => ({
  useActivePositions: () => ({
    data: {
      value: [
        {
          id: 'pos-1',
          name: 'Guru IPA',
          code: null,
          isActive: true,
          category: { id: 'cat-1', code: 'ACADEMIC', name: 'Akademik' },
        },
        {
          id: 'pos-2',
          name: 'Kepala Sekolah',
          code: null,
          isActive: true,
          category: { id: 'cat-1', code: 'MANAGEMENT', name: 'Pimpinan' },
        },
      ],
    },
  }),
}))

vi.mock('../employment-type/composables/useEmploymentTypes', () => ({
  useAllEmploymentTypes: () => ({
    data: { value: [{ id: 'et-1', code: 'GTY', name: 'GTY' }] },
  }),
}))

const sampleEmployee: Employee = {
  id: 'emp-1',
  userId: 'u-1',
  nip: '19800101',
  nuptk: null,
  employmentTypeId: 'et-1',
  employmentType: { id: 'et-1', code: 'GTY', name: 'GTY' },
  positions: [
    {
      id: 'ep-1',
      positionId: 'pos-1',
      hireDate: '2025-01-01',
      isPrimary: true,
      position: {
        id: 'pos-1',
        name: 'Guru IPA',
        code: null,
        isActive: true,
        category: { id: 'cat-1', code: 'ACADEMIC', name: 'Akademik' },
      },
    },
  ],
  user: {
    id: 'u-1',
    username: 'budi',
    isActive: true,
    profile: {
      name: 'Budi Santoso',
      gender: 'MALE',
    },
  },
  personal: {
    nik: '3205012345678901',
    birthPlace: 'Garut',
    birthDate: '1980-01-01',
    email: null,
    phone: null,
  },
}

async function mountView(component: object, url: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/staff', component: EmployeeListView },
      { path: '/staff/accounts', component: EmployeeAccountView },
      { path: '/staff/create', component: { template: '<div/>' } },
      { path: '/profile/:role/:id', component: { template: '<div/>' } },
    ],
  })
  await router.push(url)
  await router.isReady()
  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(component))
    },
  })
  const wrapper = mount(Host, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
    },
  })
  await flushPromises()
  return wrapper
}

describe('Employee views', () => {
  it('shows the NIK only with the permission for personal data', async () => {
    listMock.mockResolvedValue({
      data: [sampleEmployee],
      meta: { total: 1, page: 1, limit: 10 },
    })
    heldPermissions.clear()
    const hidden = await mountView(EmployeeListView, '/staff')
    expect(hidden.text()).toContain('Budi Santoso')
    expect(hidden.text()).not.toContain('NIK')

    heldPermissions.add('employees.read-personal')
    const shown = await mountView(EmployeeListView, '/staff')
    expect(shown.text()).toContain('3205012345678901')
    heldPermissions.clear()
  })

  it('renders EmployeeListView rows and gates create/import actions on permissions', async () => {
    listMock.mockResolvedValue({
      data: [sampleEmployee],
      meta: { total: 1, page: 1, limit: 10 },
    })
    heldPermissions.clear()
    heldPermissions.add('employees.read')

    const readonlyWrapper = await mountView(EmployeeListView, '/staff')
    expect(readonlyWrapper.text()).toContain('Budi Santoso')
    expect(readonlyWrapper.text()).not.toContain('Tambah Pegawai')
    expect(readonlyWrapper.text()).not.toContain('Import / Export')

    heldPermissions.add('employees.create')
    heldPermissions.add('employees.update')
    const adminWrapper = await mountView(EmployeeListView, '/staff')
    expect(adminWrapper.text()).toContain('Tambah Pegawai')
    expect(adminWrapper.text()).toContain('Import / Export')
  })

  it('uses listAll when positionFilter is set in EmployeeAccountView so later pages are never missed', async () => {
    listMock.mockReset()
    listAllMock.mockResolvedValue([sampleEmployee])
    heldPermissions.clear()
    heldPermissions.add('employees.read')

    const wrapper = await mountView(
      EmployeeAccountView,
      '/staff/accounts?positionId=pos-2',
    )
    expect(listAllMock).toHaveBeenCalled()
    expect(wrapper.text()).not.toContain('Budi Santoso')
  })
})
