// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import {
  buildSalaryComponentPayload,
  salaryComponentSchema,
} from './component/schemas/salaryComponentSchema'
import {
  buildSalaryAssignmentPayload,
  salaryAssignmentSchema,
} from './assignment/schemas/salaryAssignmentSchema'
import SalaryComponentView from './component/views/SalaryComponentView.vue'
import SalaryAssignmentView from './assignment/views/SalaryAssignmentView.vue'
import type { SalaryAssignment } from './assignment/types'
import type { SalaryComponent } from './component/types'

const heldPermissions = new Set<string>()
const listComponentsMock = vi.fn()
const listAssignmentsMock = vi.fn()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => heldPermissions.has(perm),
  }),
}))

vi.mock('./component/api/salaryComponentApi', () => ({
  salaryComponentApi: {
    list: (...args: unknown[]) => listComponentsMock(...args),
    create: vi.fn(),
    update: vi.fn(),
    remove: vi.fn(),
  },
}))

vi.mock('./assignment/api/salaryAssignmentApi', () => ({
  salaryAssignmentApi: {
    listByUser: (...args: unknown[]) => listAssignmentsMock(...args),
    create: vi.fn(),
    remove: vi.fn(),
  },
}))

vi.mock('@/features/lookup/composables/useLookups', () => ({
  useEmployeeLookup: () => ({
    data: {
      value: [{ userId: 'u-1', name: 'Budi Santoso', username: '198001' }],
    },
    isPending: { value: false },
  }),
}))

const sampleComponents: SalaryComponent[] = [
  {
    id: 'c-1',
    code: 'GAPOK',
    name: 'Gaji Pokok',
    type: 'BASE',
    driver: null,
    isActive: true,
  },
  {
    id: 'c-2',
    code: 'UANG_MAKAN',
    name: 'Uang Makan',
    type: 'ATTENDANCE_DRIVEN',
    driver: 'PRESENT_DAYS',
    isActive: true,
  },
]

const sampleAssignments: SalaryAssignment[] = [
  {
    id: 'a-1',
    userId: 'u-1',
    componentId: 'c-1',
    amount: 3_000_000,
    rate: null,
    effectiveFrom: '2026-01-01',
    effectiveTo: null,
    createdById: 'admin-1',
    holder: { id: 'u-1', displayName: 'Budi Santoso' },
    component: {
      id: 'c-1',
      code: 'GAPOK',
      name: 'Gaji Pokok',
      type: 'BASE',
      driver: null,
    },
  },
  {
    id: 'a-2',
    userId: 'u-1',
    componentId: 'c-1',
    amount: 2_500_000,
    rate: null,
    effectiveFrom: '2025-01-01',
    effectiveTo: '2025-12-31',
    createdById: 'admin-1',
    holder: { id: 'u-1', displayName: 'Budi Santoso' },
    component: {
      id: 'c-1',
      code: 'GAPOK',
      name: 'Gaji Pokok',
      type: 'BASE',
      driver: null,
    },
  },
]

function mountWithProviders(
  component: object,
  props?: Record<string, unknown>,
) {
  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(component, props))
    },
  })
  return mount(Host, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
    },
  })
}

describe('Payroll config schemas', () => {
  it('validates salaryComponentSchema code regex and driver rules', () => {
    expect(
      salaryComponentSchema.safeParse({
        code: 'gapok_1',
        name: 'Gaji Pokok',
        type: 'BASE',
      }).success,
    ).toBe(false)

    expect(
      salaryComponentSchema.safeParse({
        code: 'UANG_MAKAN',
        name: 'Uang Makan',
        type: 'ATTENDANCE_DRIVEN',
      }).success,
    ).toBe(false)

    expect(
      salaryComponentSchema.safeParse({
        code: 'POT_BPJS',
        name: 'Potongan BPJS',
        type: 'DEDUCTION',
      }).success,
    ).toBe(true)

    const basePayload = buildSalaryComponentPayload({
      code: 'GAPOK',
      name: 'Gaji Pokok',
      type: 'BASE',
      driver: 'PRESENT_DAYS',
      isActive: true,
    })
    expect(basePayload.driver).toBeNull()
  })

  it('validates salaryAssignmentSchema integer Rupiah and maps rate vs amount', () => {
    expect(
      salaryAssignmentSchema.safeParse({
        componentId: '00000000-0000-4000-8000-000000000001',
        value: '1500.50',
        effectiveFrom: '2026-01-01',
      }).success,
    ).toBe(false)

    expect(
      salaryAssignmentSchema.safeParse({
        componentId: '00000000-0000-4000-8000-000000000001',
        value: '-100',
        effectiveFrom: '2026-01-01',
      }).success,
    ).toBe(false)

    const valid = salaryAssignmentSchema.parse({
      componentId: '00000000-0000-4000-8000-000000000001',
      value: '25000',
      effectiveFrom: '2026-01-01',
    })
    expect(buildSalaryAssignmentPayload('u-1', valid, true)).toEqual({
      userId: 'u-1',
      componentId: valid.componentId,
      amount: null,
      rate: 25000,
      effectiveFrom: '2026-01-01',
    })
    expect(buildSalaryAssignmentPayload('u-1', valid, false)).toEqual({
      userId: 'u-1',
      componentId: valid.componentId,
      amount: 25000,
      rate: null,
      effectiveFrom: '2026-01-01',
    })
  })
})

describe('Payroll config views', () => {
  it('gates SalaryComponentView create button on payroll-components.create', async () => {
    listComponentsMock.mockResolvedValue(sampleComponents)
    heldPermissions.clear()
    heldPermissions.add('payroll-components.read')

    const readonlyWrapper = mountWithProviders(SalaryComponentView)
    await flushPromises()
    expect(readonlyWrapper.text()).toContain('Gaji Pokok')
    expect(readonlyWrapper.text()).not.toContain('Tambah Komponen')

    heldPermissions.add('payroll-components.create')
    const writeWrapper = mountWithProviders(SalaryComponentView)
    await flushPromises()
    expect(writeWrapper.text()).toContain('Tambah Komponen')
  })

  it('splits current vs superseded assignments and gates actions on payroll-salaries.update', async () => {
    listComponentsMock.mockResolvedValue(sampleComponents)
    listAssignmentsMock.mockResolvedValue(sampleAssignments)
    heldPermissions.clear()
    heldPermissions.add('payroll-salaries.read')

    const wrapper = mountWithProviders(SalaryAssignmentView, {
      initialUserId: 'u-1',
    })
    await flushPromises()
    expect(wrapper.text()).toContain('Gaji Pokok')
    expect(wrapper.text()).toContain('Riwayat Penetapan Sebelumnya')
    expect(wrapper.text()).toContain('2025-01-01')
    expect(wrapper.text()).not.toContain('Tetapkan Gaji')
    expect(wrapper.text()).not.toContain('Hapus Penetapan')

    heldPermissions.add('payroll-salaries.update')
    const adminWrapper = mountWithProviders(SalaryAssignmentView, {
      initialUserId: 'u-1',
    })
    await flushPromises()
    expect(adminWrapper.text()).toContain('Tetapkan Gaji')
    expect(adminWrapper.text()).toContain('Hapus Penetapan')
  })
})
